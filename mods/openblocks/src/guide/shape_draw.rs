//! How a guide's shape is drawn (`GuideAdvancedRenderer`, `GuideRendererSelector`): one see-through
//! box for each cell, its light added to the picture.
//!
//! The largest shape has a hundred thousand boxes, more than the engine draws copies or quads of. So
//! the shape goes to the graphics card once, as one bit for each cell, and the shader follows each
//! pixel's ray through the cells (`shaders/pipeline/guide.wgsl`). What is handed over for each picture
//! is the same few quads, however many boxes there are: the outsides of [`Slab`]s, slices of the
//! shape, so that a creature that stands in the shape hides what is behind it.
//!
//! The original draws the boxes after creatures and before see-through blocks, where a mod cannot
//! draw a shader's light here. So the shape is drawn before both, whole, and what is seen through
//! glass is right. Only where a creature or a chest is behind a box ([`Thing`]) the slabs are drawn
//! after them, or it would cover the light of the boxes before it.

use super::shape_solids::Cell;

/// Ticks until a new shape has its full size.
const TICKS: u64 = 10;

/// The scale of the shape and of the one it replaces, so many ticks after the change.
pub fn scales(ticks: u64) -> [f32; 2] {
    let new = ticks.min(TICKS) as f32 / TICKS as f32;
    [new, 1.0 - new]
}

/// Cells of a brick along each axis. The shader steps over an empty brick at once.
const BRICK: u32 = 8;

/// A shape as bits: x first, then y, then z, 32 to a word; after the cells the same for the bricks.
#[derive(Debug, PartialEq, Eq)]
pub struct Bits {
    /// The lowest cell of the box around the shape.
    pub low: Cell,
    pub size: [u32; 3],
    pub words: Vec<u32>,
    /// The first word of the bricks.
    pub bricks: u32,
}

fn place(at: [u32; 3], size: [u32; 3]) -> usize {
    (at[0] + size[0] * (at[1] + size[1] * at[2])) as usize
}

impl Bits {
    /// None for a shape without a cell.
    pub fn of(cells: &[Cell]) -> Option<Self> {
        let first = *cells.first()?;
        let (low, high) = cells.iter().fold((first, first), |(low, high), cell| {
            (
                std::array::from_fn(|i| low[i].min(cell[i])),
                std::array::from_fn(|i| high[i].max(cell[i])),
            )
        });
        let size: [u32; 3] = std::array::from_fn(|i| high[i].abs_diff(low[i]) + 1);
        let coarse = size.map(|v| v.div_ceil(BRICK));
        let count = |size: [u32; 3]| size.iter().product::<u32>().div_ceil(32);
        let bricks = count(size);
        let mut words = vec![0; (bricks + count(coarse)) as usize];
        for cell in cells {
            let at: [u32; 3] = std::array::from_fn(|i| cell[i].abs_diff(low[i]));
            let bit = place(at, size);
            words[bit / 32] |= 1 << (bit % 32);
            let bit = place(at.map(|v| v / BRICK), coarse);
            words[bricks as usize + bit / 32] |= 1 << (bit % 32);
        }
        Some(Self {
            low,
            size,
            words,
            bricks,
        })
    }
}

/// The most slices of a shape.
const SLABS: u32 = 16;

/// A slice of the shape, from the shape's lowest corner in blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slab {
    pub low: [f64; 3],
    pub high: [f64; 3],
}

/// The slices of a shape for an eye at `eye`, from its lowest corner: across the way it looks at the
/// shape, so that each one hides behind the one before.
pub fn slabs(size: [u32; 3], eye: [f64; 3]) -> Vec<Slab> {
    let off = |i: usize| (eye[i] / f64::from(size[i]) - 0.5).abs();
    let along = (0..3)
        .max_by(|a, b| off(*a).total_cmp(&off(*b)))
        .unwrap_or(0);
    let thick = size[along].div_ceil(SLABS);
    (0..size[along])
        .step_by(thick as usize)
        .map(|from| {
            let mut slab = Slab {
                low: [0.0; 3],
                high: size.map(f64::from),
            };
            slab.low[along] = f64::from(from);
            slab.high[along] = f64::from((from + thick).min(size[along]));
            slab
        })
        .collect()
}

/// The whole shape as one slice.
pub fn whole(size: [u32; 3]) -> Slab {
    Slab {
        low: [0.0; 3],
        high: size.map(f64::from),
    }
}

/// How far a slab's quads lie inside it: before its boxes, and on no block's face.
const INSET: f64 = 0.025;
/// Nearer than this a slab's outside may lie before what the view shows at all.
const NEAR: f64 = 0.4;
/// Half the box around the eye that stands for a slab the eye is in.
const AROUND: f64 = 0.15;

impl Slab {
    /// The quads whose pixels' rays meet this slab: its sides that look at the eye, or a small box
    /// around the eye when that is in the slab.
    pub fn quads(&self, eye: [f64; 3]) -> Vec<[[f64; 3]; 4]> {
        let inside = (0..3).all(|i| self.low[i] - NEAR < eye[i] && eye[i] < self.high[i] + NEAR);
        let (low, high) = if inside {
            (eye.map(|v| v - AROUND), eye.map(|v| v + AROUND))
        } else {
            (self.low.map(|v| v + INSET), self.high.map(|v| v - INSET))
        };
        let mut quads = Vec::new();
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            for (at, seen) in [
                (low[axis], eye[axis] < low[axis]),
                (high[axis], eye[axis] > high[axis]),
            ] {
                if !inside && !seen {
                    continue;
                }
                let corner = |a: f64, b: f64| {
                    let mut corner = [at; 3];
                    (corner[u], corner[v]) = (a, b);
                    corner
                };
                quads.push([
                    corner(low[u], high[v]),
                    corner(low[u], low[v]),
                    corner(high[u], low[v]),
                    corner(high[u], high[v]),
                ]);
            }
        }
        quads
    }
}

/// A box in the world around a creature or a block the game draws like one.
pub type Thing = [[f64; 3]; 2];

/// Whether a shape between the corners `low` and `high` may lie before `thing` for this eye.
pub fn is_before([low, high]: Thing, thing: Thing, eye: [f64; 3]) -> bool {
    let middle: [f64; 3] = std::array::from_fn(|i| (thing[0][i] + thing[1][i]) / 2.0);
    let half: [f64; 3] = std::array::from_fn(|i| (thing[1][i] - thing[0][i]) / 2.0);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for i in 0..3 {
        let (low, high) = (low[i] - half[i], high[i] + half[i]);
        let way = middle[i] - eye[i];
        if way.abs() < 1e-9 {
            if eye[i] < low || eye[i] > high {
                return false;
            }
            continue;
        }
        let (a, b) = ((low - eye[i]) / way, (high - eye[i]) / way);
        from = from.max(a.min(b));
        to = to.min(a.max(b));
    }
    from <= to
}

/// Points all over a thing, less than a block apart unless it is very large.
pub fn points(thing: Thing) -> impl Iterator<Item = [f64; 3]> {
    let size: [f64; 3] = std::array::from_fn(|i| thing[1][i] - thing[0][i]);
    let steps = size.map(|v| (v.ceil() as u32).clamp(1, 5));
    let at =
        move |i: usize, step: u32| thing[0][i] + size[i] * f64::from(step) / f64::from(steps[i]);
    (0..=steps[0]).flat_map(move |x| {
        (0..=steps[1])
            .flat_map(move |y| (0..=steps[2]).map(move |z| [at(0, x), at(1, y), at(2, z)]))
    })
}

/// The cells from the eye through `to`, as far as `far`, each about once.
pub fn on_the_way(eye: [f64; 3], to: [f64; 3], far: f64) -> impl Iterator<Item = [i32; 3]> {
    let way: [f64; 3] = std::array::from_fn(|i| to[i] - eye[i]);
    let length = way.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-6);
    let mut last = None;
    (0..(far * 2.0) as u32)
        .map(move |step| {
            let part = f64::from(step) / 2.0 / length;
            std::array::from_fn(|i| (eye[i] + way[i] * part).floor() as i32)
        })
        .filter(move |at| last.replace(*at) != Some(*at))
}

/// Whether the game draws this block after creatures, blended over what is behind it.
pub fn is_blended(block: &str) -> bool {
    let name = block.rsplit(':').next().unwrap_or(block);
    name.ends_with("stained_glass")
        || name.ends_with("stained_glass_pane")
        || matches!(
            name,
            "tinted_glass"
                | "ice"
                | "frosted_ice"
                | "slime_block"
                | "honey_block"
                | "nether_portal"
                | "water"
                | "bubble_column"
        )
}

/// Which parts of the buffer hold which shape.
#[derive(Debug, Default)]
pub struct Room {
    /// First word, count and whose they are, by the first word.
    taken: Vec<(u32, u32, u64)>,
}

impl Room {
    /// The first of `count` free words among `all`; none when no gap is wide enough.
    pub fn take(&mut self, owner: u64, count: u32, all: u32) -> Option<u32> {
        let mut from = 0;
        let mut at = 0;
        for (start, length, _) in &self.taken {
            if start - from >= count {
                break;
            }
            from = start + length;
            at += 1;
        }
        if all.checked_sub(from)? < count {
            return None;
        }
        self.taken.insert(at, (from, count, owner));
        Some(from)
    }

    pub fn free(&mut self, owner: u64) {
        self.taken.retain(|(_, _, other)| *other != owner);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_shape_grows_as_the_old_one_shrinks() {
        assert_eq!(scales(0), [0.0, 1.0]);
        assert_eq!(scales(5), [0.5, 0.5]);
        assert_eq!(scales(10), [1.0, 0.0]);
        assert_eq!(scales(u64::MAX), [1.0, 0.0]);
    }

    #[test]
    fn every_cell_and_its_brick_has_its_bit() {
        let cells = [[-3, 0, 2], [6, 9, 2], [6, 9, 20]];
        let bits = Bits::of(&cells).unwrap();
        assert_eq!((bits.low, bits.size), ([-3, 0, 2], [10, 10, 19]));
        assert_eq!(bits.bricks, 60);
        let set = |words: &[u32]| words.iter().map(|w| w.count_ones()).sum::<u32>();
        assert_eq!(set(&bits.words[..60]), 3);
        assert_eq!(set(&bits.words[60..]), 3);
        let bit = 9 + 10 * (9 + 10 * 18);
        assert_eq!(bits.words[bit / 32] >> (bit % 32) & 1, 1);
        assert_eq!(Bits::of(&[]), None);
    }

    #[test]
    fn slabs_fill_the_shape_and_do_not_overlap() {
        for size in [[1, 1, 1], [17, 17, 17], [129, 5, 40], [257, 257, 257]] {
            for eye in [[-20.0, 3.0, 3.0], [2.0, 400.0, 1.0], [0.5, 0.5, 0.5]] {
                let slabs = slabs(size, eye);
                assert!(slabs.len() <= SLABS as usize);
                let volume = |s: &Slab| (0..3).map(|i| s.high[i] - s.low[i]).product::<f64>();
                let whole = size.map(f64::from).iter().product::<f64>();
                assert_eq!(slabs.iter().map(volume).sum::<f64>(), whole);
                assert!(slabs.iter().flat_map(|s| s.low).all(|v| v.fract() == 0.0));
            }
        }
    }

    #[test]
    fn a_slab_is_seen_by_its_sides_or_from_inside() {
        let slab = Slab {
            low: [0.0; 3],
            high: [4.0; 3],
        };
        assert_eq!(slab.quads([-5.0, 2.0, 2.0]).len(), 1);
        assert_eq!(slab.quads([-5.0, 9.0, 9.0]).len(), 3);
        let around = slab.quads([2.0, 2.0, 2.0]);
        assert_eq!(around.len(), 6);
        assert!(around
            .iter()
            .flatten()
            .flatten()
            .all(|v| (v - 2.0).abs() < 0.2));
        // So near that the side itself would be cut away.
        assert_eq!(slab.quads([-0.1, 2.0, 2.0]).len(), 6);
    }

    #[test]
    fn no_quad_lies_on_a_blocks_face() {
        for slab in slabs([9, 9, 40], [-3.0, 14.0, 90.0]) {
            let quads = slab.quads([-3.0, 14.0, 90.0]);
            assert!(!quads.is_empty());
            for v in quads.iter().flatten().flatten() {
                let off = (v - v.round()).abs();
                assert!(off > 0.02 && off < 0.05, "{v}");
            }
        }
    }

    #[test]
    fn a_shape_is_before_what_is_in_it_or_behind_it() {
        let shape = [[0.0; 3], [5.0; 3]];
        let pig = |x: f64, y: f64| [[x, y, 2.0], [x + 1.0, y + 1.0, 3.0]];
        let eye = [-10.0, 2.5, 2.5];
        assert!(is_before(shape, pig(2.0, 2.0), eye));
        assert!(is_before(shape, pig(30.0, 2.0), eye));
        assert!(!is_before(shape, pig(-5.0, 2.0), eye));
        assert!(!is_before(shape, pig(2.0, 20.0), eye));
        assert!(is_before(shape, pig(30.0, 2.0), [2.0; 3]));
    }

    #[test]
    fn the_way_to_a_thing_starts_at_the_eye() {
        let way: Vec<_> = on_the_way([0.5; 3], [1.5, 0.5, 0.5], 2.5).collect();
        assert_eq!(way, [[0, 0, 0], [1, 0, 0], [2, 0, 0]]);
        assert_eq!(points([[0.0; 3], [2.0, 1.0, 1.0]]).count(), 3 * 2 * 2);
        assert!(is_blended("minecraft:red_stained_glass") && is_blended("minecraft:water"));
        assert!(!is_blended("minecraft:glass") && !is_blended("minecraft:packed_ice"));
    }

    #[test]
    fn room_is_given_back() {
        let mut room = Room::default();
        assert_eq!(room.take(1, 10, 30), Some(0));
        assert_eq!(room.take(2, 10, 30), Some(10));
        assert_eq!(room.take(3, 11, 30), None);
        room.free(1);
        assert_eq!(room.take(3, 11, 30), None);
        assert_eq!(room.take(4, 4, 30), Some(0));
        assert_eq!(room.take(5, 6, 30), Some(4));
        assert_eq!(room.take(6, 10, 30), Some(20));
        assert_eq!(room.take(7, 1, 30), None);
    }
}
