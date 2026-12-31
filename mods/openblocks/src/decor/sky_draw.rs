//! What is drawn of the active sky blocks (`TileEntitySkyRenderer`): the outside of each, which
//! hides the world behind it and leaves the sky.

/// How far off one is drawn (`getMaxRenderDistanceSquared` is 65536).
pub const VIEW: f64 = 256.0;
/// The engine draws 4096 such faces in one view, from all mods together.
const MOST: usize = 3072;

pub type Corners = [[f64; 3]; 4];

/// The outside of a number of active blocks: none of it between two of them, and faces beside each
/// other in one plane joined into rectangles, so that a whole ceiling is one.
#[derive(Debug, Default)]
pub struct Hull {
    faces: Vec<Face>,
}

/// A rectangle in a plane across `axis`; `low` and `high` are its corners along the next two axes.
#[derive(Clone, Copy, Debug)]
struct Face {
    axis: usize,
    /// Whether it looks along the axis or against it.
    ahead: bool,
    plane: i32,
    low: [i32; 2],
    high: [i32; 2],
}

impl Hull {
    pub fn of(blocks: &[[i32; 3]]) -> Self {
        let mut faces = Vec::new();
        for axis in 0..3 {
            let mut lines: Vec<[i32; 3]> = blocks
                .iter()
                .map(|block| [block[(axis + 2) % 3], block[(axis + 1) % 3], block[axis]])
                .collect();
            lines.sort_unstable();
            lines.dedup();
            // Blocks that touch along the axis follow each other now.
            let touch = |[v, u, a]: [i32; 3], next: Option<&[i32; 3]>| {
                next.is_some_and(|&next| next == [v, u, a.saturating_add(1)])
            };
            let (mut ahead, mut back) = (Vec::new(), Vec::new());
            for (i, &line) in lines.iter().enumerate() {
                let [v, u, a] = line;
                if !touch(line, lines.get(i + 1)) {
                    ahead.push([a.saturating_add(1), v, u]);
                }
                if i == 0 || !touch(lines[i - 1], Some(&line)) {
                    back.push([a, v, u]);
                }
            }
            join(&mut faces, axis, true, ahead);
            join(&mut faces, axis, false, back);
        }
        Self { faces }
    }

    /// What an eye sees of it, the nearest first: nothing that looks away.
    pub fn seen(&self, eye: [f64; 3]) -> Vec<Corners> {
        let mut seen: Vec<(f64, &Face)> = self
            .faces
            .iter()
            .filter(|face| {
                let plane = f64::from(face.plane);
                if face.ahead {
                    eye[face.axis] > plane
                } else {
                    eye[face.axis] < plane
                }
            })
            .map(|face| (face.distance(eye), face))
            .collect();
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        seen.truncate(MOST);
        seen.into_iter().map(|(_, face)| face.corners()).collect()
    }
}

/// Joins the faces of one direction, each given as its plane and its place along the axis after
/// next and the next one: first into rows, then rows of the same ends into rectangles.
fn join(faces: &mut Vec<Face>, axis: usize, ahead: bool, mut cells: Vec<[i32; 3]>) {
    cells.sort_unstable();
    // `[plane, from, to, v]`
    let mut rows: Vec<[i32; 4]> = Vec::new();
    for [plane, v, u] in cells {
        match rows.last_mut() {
            Some(row) if row[0] == plane && row[3] == v && row[2] == u => {
                row[2] = u.saturating_add(1);
            }
            _ => rows.push([plane, u, u.saturating_add(1), v]),
        }
    }
    rows.sort_unstable();
    let first = faces.len();
    for [plane, from, to, v] in rows {
        match faces[first..].last_mut() {
            Some(face)
                if face.plane == plane
                    && face.low[0] == from
                    && face.high[0] == to
                    && face.high[1] == v =>
            {
                face.high[1] = v.saturating_add(1);
            }
            _ => faces.push(Face {
                axis,
                ahead,
                plane,
                low: [from, v],
                high: [to, v.saturating_add(1)],
            }),
        }
    }
}

impl Face {
    fn corners(&self) -> Corners {
        let ([u0, v0], [u1, v1]) = (self.low, self.high);
        [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|[u, v]| {
            let mut corner = [0.0; 3];
            corner[self.axis] = f64::from(self.plane);
            corner[(self.axis + 1) % 3] = f64::from(u);
            corner[(self.axis + 2) % 3] = f64::from(v);
            corner
        })
    }

    /// To its nearest point, squared.
    fn distance(&self, eye: [f64; 3]) -> f64 {
        let across = eye[self.axis] - f64::from(self.plane);
        let beside = |i: usize| {
            let at = eye[(self.axis + 1 + i) % 3];
            at - at.clamp(f64::from(self.low[i]), f64::from(self.high[i]))
        };
        across.powi(2) + beside(0).powi(2) + beside(1).powi(2)
    }
}

/// Which blocks a picture asked for, whatever their order: the hull is only made again when this
/// changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    count: u64,
    sum: u64,
}

impl Mark {
    pub fn of(blocks: &[[i32; 3]]) -> Self {
        let sum = blocks.iter().fold(0u64, |sum, block| {
            let mixed = block.iter().fold(0u64, |mixed, &at| {
                // The steps of SplitMix64.
                let mixed =
                    (mixed ^ u64::from(at.cast_unsigned())).wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                mixed ^ (mixed >> 31)
            });
            sum.wrapping_add(mixed)
        });
        Self {
            count: blocks.len() as u64,
            sum,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn faces(eye: [f64; 3], blocks: &[[i32; 3]]) -> Vec<Corners> {
        Hull::of(blocks).seen(eye)
    }

    fn roof(side: i32) -> Vec<[i32; 3]> {
        (0..side)
            .flat_map(|x| (0..side).map(move |z| [x, 10, z]))
            .collect()
    }

    #[test]
    fn an_eye_sees_the_sides_turned_to_it() {
        let one = [[0, 0, 0]];
        let ahead = faces([0.5, 0.5, -3.0], &one);
        assert_eq!(
            ahead,
            [[[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]]
        );
        assert_eq!(faces([-3.0, 4.0, -3.0], &one).len(), 3);
        assert!(faces([0.5, 0.5, 0.5], &one).is_empty());
    }

    #[test]
    fn two_beside_each_other_are_one_box() {
        let two = [[1, 0, 0], [0, 0, 0], [1, 0, 0]];
        assert_eq!(faces([3.0, 0.5, 0.5], &two).len(), 1);
        assert_eq!(
            faces([0.5, 0.5, -3.0], &two),
            [[[0.0; 3], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0], [0.0, 1.0, 0.0]]]
        );
        assert_eq!(faces([3.0, 0.5, -3.0], &two).len(), 2);
    }

    #[test]
    fn a_large_ceiling_is_one_rectangle() {
        for side in [64, 200] {
            let drawn = faces([0.5, 0.0, 0.5], &roof(side));
            let far = f64::from(side);
            assert_eq!(drawn.len(), 1);
            assert_eq!(drawn[0][2], [far, 10.0, far]);
        }
        assert_eq!(Hull::of(&roof(200)).faces.len(), 6);
    }

    /// The rectangles cover each open side of each block once and nothing else.
    #[test]
    fn nothing_is_left_out_or_covered_twice() {
        let mut seed = 7u32;
        let mut blocks = Vec::new();
        for i in 0..6 * 6 * 6 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            if seed >> 16 & 3 != 0 {
                blocks.push([i % 6 - 3, i / 6 % 6 - 3, i / 36 - 3]);
            }
        }
        let solid: BTreeSet<_> = blocks.iter().copied().collect();
        let mut open = Vec::new();
        for &block in &solid {
            for axis in 0..3 {
                for ahead in [false, true] {
                    let mut beside = block;
                    beside[axis] += if ahead { 1 } else { -1 };
                    if !solid.contains(&beside) {
                        let plane = block[axis] + i32::from(ahead);
                        open.push((
                            axis,
                            ahead,
                            plane,
                            block[(axis + 1) % 3],
                            block[(axis + 2) % 3],
                        ));
                    }
                }
            }
        }
        let mut drawn = Vec::new();
        for face in Hull::of(&blocks).faces {
            for u in face.low[0]..face.high[0] {
                for v in face.low[1]..face.high[1] {
                    drawn.push((face.axis, face.ahead, face.plane, u, v));
                }
            }
        }
        open.sort_unstable();
        drawn.sort_unstable();
        assert_eq!(drawn, open);
    }

    #[test]
    fn the_nearest_are_drawn_when_there_are_too_many() {
        let apart: Vec<_> = roof(64)
            .iter()
            .map(|[x, y, z]| [x * 2, *y, z * 2])
            .collect();
        let drawn = faces([0.5, 0.0, 0.5], &apart);
        assert_eq!(drawn.len(), MOST);
        assert_eq!(drawn[0][0], [0.0, 10.0, 0.0]);
    }

    #[test]
    fn the_same_blocks_in_any_order_have_one_mark() {
        let mut blocks = roof(20);
        let mark = Mark::of(&blocks);
        blocks.reverse();
        assert_eq!(Mark::of(&blocks), mark);
        blocks[0][0] += 1;
        assert_ne!(Mark::of(&blocks), mark);
        assert_ne!(Mark::of(&blocks[1..]), mark);
    }

    /// `cargo test --release -- --ignored --nocapture sky_draw`
    #[test]
    #[ignore = "a measurement"]
    fn how_long_20000_blocks_take() {
        let holes: Vec<_> = roof(160)
            .into_iter()
            .filter(|[x, _, z]| (x * 7 + z * 13) % 5 != 0)
            .collect();
        for (name, blocks) in [("whole", roof(141)), ("with holes", holes)] {
            let clock = std::time::Instant::now;
            let start = clock();
            let mark = Mark::of(&blocks);
            let marked = start.elapsed();
            let start = clock();
            let hull = Hull::of(&blocks);
            let made = start.elapsed();
            let start = clock();
            let seen = hull.seen([70.0, 0.0, 70.0]).len();
            let looked = start.elapsed();
            println!(
                "{name}: {} blocks, {} faces, {seen} seen; mark {marked:?} {mark:?}, hull {made:?}, seen {looked:?}",
                blocks.len(),
                hull.faces.len()
            );
        }
    }
}
