//! The lines the village highlighter shows: the edges of its marked sections, as thin boxes.

use std::collections::BTreeSet;

use super::village_highlighter::corner;

/// Half a line's width, in blocks.
const HALF: f32 = 1.0 / 16.0;

/// A line's box, from its low to its high corner.
pub type Line = [[f32; 3]; 2];

/// The edges of the sections `marked` (offsets from the section of `pos`), seen from `pos`. An
/// edge that sections share is there once.
pub fn edges(pos: [i32; 3], marked: &[[i32; 3]]) -> Vec<Line> {
    let mut found = BTreeSet::new();
    for section in marked {
        for axis in 0..3 {
            for (first, second) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let mut from = *section;
                from[(axis + 1) % 3] += first;
                from[(axis + 2) % 3] += second;
                found.insert((axis, from));
            }
        }
    }
    let line = |(axis, from): (usize, [i32; 3])| {
        let mut to = from;
        to[axis] += 1;
        let place = |offset, half: f32| {
            let at = corner(pos, offset);
            std::array::from_fn(|i| (at[i] - pos[i]) as f32 + half)
        };
        [place(from, -HALF), place(to, HALF)]
    };
    found.into_iter().map(line).collect()
}

/// The faces of a line's box, each corner turning the way the game draws outsides.
pub fn faces([low, high]: Line) -> [[[f32; 3]; 4]; 6] {
    let [a, b, c] = low;
    let [x, y, z] = high;
    [
        [[a, b, z], [a, b, c], [x, b, c], [x, b, z]],
        [[a, y, c], [a, y, z], [x, y, z], [x, y, c]],
        [[x, y, c], [x, b, c], [a, b, c], [a, y, c]],
        [[a, y, z], [a, b, z], [x, b, z], [x, y, z]],
        [[a, y, c], [a, b, c], [a, b, z], [a, y, z]],
        [[x, y, z], [x, b, z], [x, b, c], [x, y, c]],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_has_twelve_edges() {
        let lines = edges([5, 70, -3], &[[0, 0, 0]]);
        assert_eq!(lines.len(), 12);
        let low = lines.iter().map(|line| line[0]);
        assert!(low.clone().all(|at| at[0] <= 11.0 && at[1] <= 10.0));
        assert!(low.clone().any(|at| at == [-5.0625, -6.0625, -13.0625]));
    }

    #[test]
    fn a_shared_edge_is_drawn_once() {
        assert_eq!(edges([0; 3], &[[0, 0, 0], [1, 0, 0]]).len(), 20);
        assert!(edges([0; 3], &[]).is_empty());
    }

    #[test]
    fn faces_look_outwards() {
        for face in faces([[0.0; 3], [1.0; 3]]) {
            let [p, q, r, _] = face;
            let u: [f32; 3] = std::array::from_fn(|i| q[i] - p[i]);
            let v: [f32; 3] = std::array::from_fn(|i| r[i] - q[i]);
            let normal = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let out: f32 = (0..3).map(|i| normal[i] * (p[i] + r[i] - 1.0)).sum();
            assert!(out > 0.0, "{face:?}");
        }
    }
}
