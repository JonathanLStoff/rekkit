//! What is drawn of the active sky blocks (`TileEntitySkyRenderer`): the outside of each, which
//! hides the world behind it and leaves the sky.

use std::collections::BTreeSet;

/// How far off one is drawn (`getMaxRenderDistanceSquared` is 65536).
pub const VIEW: f64 = 256.0;
/// The engine draws 4096 such faces in one view, from all mods together.
const MOST: usize = 3072;

pub type Corners = [[f64; 3]; 4];

/// The faces an eye sees of the active blocks at `blocks`, the nearest first: none between two of
/// them, none that looks away.
pub fn faces(eye: [f64; 3], blocks: &BTreeSet<[i32; 3]>) -> Vec<Corners> {
    let mut found: Vec<(f64, Corners)> = Vec::new();
    for &block in blocks {
        for axis in 0..3 {
            for side in [0, 1] {
                let plane = f64::from(block[axis]) + f64::from(side);
                let seen = if side == 1 {
                    eye[axis] > plane
                } else {
                    eye[axis] < plane
                };
                let mut beside = block;
                beside[axis] = beside[axis].saturating_add(side * 2 - 1);
                if seen && !blocks.contains(&beside) {
                    let face = face(block, axis, plane);
                    found.push((distance(eye, &face), face));
                }
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(MOST);
    found.into_iter().map(|(_, face)| face).collect()
}

fn face(block: [i32; 3], axis: usize, plane: f64) -> Corners {
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|[du, dv]| {
        let mut corner = block.map(f64::from);
        corner[axis] = plane;
        corner[u] += du;
        corner[v] += dv;
        corner
    })
}

/// To the middle of a face, squared.
fn distance(eye: [f64; 3], [a, _, c, _]: &Corners) -> f64 {
    let along = |i: usize| (a[i] + c[i]) / 2.0 - eye[i];
    (0..3).map(|i| along(i).powi(2)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_eye_sees_the_sides_turned_to_it() {
        let one = BTreeSet::from([[0, 0, 0]]);
        let ahead = faces([0.5, 0.5, -3.0], &one);
        assert_eq!(
            ahead,
            [[[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]]
        );
        assert_eq!(faces([-3.0, 4.0, -3.0], &one).len(), 3);
        assert!(faces([0.5, 0.5, 0.5], &one).is_empty());
    }

    #[test]
    fn nothing_is_drawn_between_two() {
        let two = BTreeSet::from([[0, 0, 0], [1, 0, 0]]);
        assert_eq!(faces([3.0, 0.5, 0.5], &two).len(), 1);
        assert_eq!(faces([3.0, 0.5, -3.0], &two).len(), 3);
    }

    #[test]
    fn the_nearest_are_drawn_when_there_are_too_many() {
        let roof: BTreeSet<_> = (0..64)
            .flat_map(|x| (0..64).map(move |z| [x, 10, z]))
            .collect();
        let drawn = faces([0.5, 0.0, 0.5], &roof);
        assert_eq!(drawn.len(), MOST);
        assert_eq!(drawn[0][0], [0.0, 10.0, 0.0]);
    }
}
