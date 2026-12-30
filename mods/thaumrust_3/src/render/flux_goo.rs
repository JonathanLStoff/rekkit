//! The surface of flux goo (`BlockFluxGooRenderer`): like a fluid's, each corner as high as the highest of the
//! four cells round it.

use crate::flux_goo::FULL;

pub const SPRITE: &str = "thaumrust_3:block/flux_goo_all";

/// How far faces are drawn inside the cell, so that they do not flicker against the block beside it.
const INSET: f32 = 0.001;

/// What the goo's faces depend on in a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// Goo of so many layers. Clay counts as one layer, wherever it is: the original looks at the material,
    /// and it gave goo that of clay.
    Goo(u8),
    /// It hides the goo's sides and bottom though one sees through it.
    Ice,
    /// An opaque full block.
    Opaque,
    /// Anything else.
    Open,
}

/// One face of the goo, in blocks from the cell's lowest corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// Counter-clockwise, seen from the side it faces.
    pub corners: [[f32; 3]; 4],
    /// Each corner's place in the sprite, 0 to 1.
    pub uvs: [[f32; 2]; 4],
    /// How bright it is drawn, by its direction alone.
    pub shade: f32,
    /// The cell, from the goo's own, whose light falls on it.
    pub lit_by: [i32; 3],
}

impl Face {
    /// ARGB.
    pub fn color(&self) -> u32 {
        let grey = (self.shade * 255.0).round() as u32;
        0xFF00_0000 | grey << 16 | grey << 8 | grey
    }
}

/// `getFluidHeight`: the height of the corner at the low x and z of the cell `x`, `z` from the goo's own.
fn corner_height(cell: &impl Fn([i32; 3]) -> Cell, x: i32, z: i32) -> f32 {
    let mut highest: f32 = 0.0;
    for [x, z] in [[x, z], [x - 1, z], [x, z - 1], [x - 1, z - 1]] {
        if matches!(cell([x, 1, z]), Cell::Goo(_)) {
            return 1.0;
        }
        if let Cell::Goo(layers) = cell([x, 0, z]) {
            highest = highest.max(f32::from(layers) / f32::from(FULL));
        }
    }
    highest
}

/// `renderWorldBlock`: the faces of the goo whose surroundings `cell` tells, by the offset from it.
pub fn faces(cell: impl Fn([i32; 3]) -> Cell) -> Vec<Face> {
    let mut faces = Vec::new();
    let corners = [[0, 0], [0, 1], [1, 1], [1, 0]];
    let mut heights = corners.map(|[x, z]| corner_height(&cell, x, z));

    if !matches!(cell([0, 1, 0]), Cell::Goo(_)) {
        heights = heights.map(|height| height - INSET);
        let [a, b, c, d] = heights;
        faces.push(Face {
            corners: [[0.0, a, 0.0], [0.0, b, 1.0], [1.0, c, 1.0], [1.0, d, 0.0]],
            uvs: [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
            shade: 1.0,
            lit_by: [0, 0, 0],
        });
    }
    if cell([0, -1, 0]) == Cell::Open {
        faces.push(Face {
            corners: [
                [0.0, INSET, 1.0],
                [0.0, INSET, 0.0],
                [1.0, INSET, 0.0],
                [1.0, INSET, 1.0],
            ],
            uvs: [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]],
            shade: 0.5,
            lit_by: [0, -1, 0],
        });
    }

    let [north_west, south_west, south_east, north_east] = heights;
    let far = 1.0 - INSET;
    // The cell beside, the shade, and the two upper corners.
    let sides = [
        (
            [0, 0, -1],
            0.8,
            [[0.0, north_west, INSET], [1.0, north_east, INSET]],
        ),
        (
            [0, 0, 1],
            0.8,
            [[1.0, south_east, far], [0.0, south_west, far]],
        ),
        (
            [-1, 0, 0],
            0.6,
            [[INSET, south_west, 1.0], [INSET, north_west, 0.0]],
        ),
        (
            [1, 0, 0],
            0.6,
            [[far, north_east, 0.0], [far, south_east, 1.0]],
        ),
    ];
    for (beside, shade, [a, b]) in sides {
        if cell(beside) != Cell::Open {
            continue;
        }
        faces.push(Face {
            corners: [a, b, [b[0], 0.0, b[2]], [a[0], 0.0, a[2]]],
            uvs: [[0.0, 1.0 - a[1]], [1.0, 1.0 - b[1]], [1.0, 1.0], [0.0, 1.0]],
            shade,
            lit_by: beside,
        });
    }
    faces
}

#[cfg(test)]
mod tests {
    use super::*;

    const AROUND: [[i32; 3]; 6] = [
        [0, 1, 0],
        [0, -1, 0],
        [1, 0, 0],
        [-1, 0, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];

    /// Goo of `own` layers among `others`, with air everywhere else.
    fn among(own: u8, others: &[([i32; 3], Cell)]) -> Vec<Face> {
        faces(|at| {
            if at == [0, 0, 0] {
                return Cell::Goo(own);
            }
            let found = others.iter().find(|(of, _)| *of == at);
            found.map_or(Cell::Open, |(_, cell)| *cell)
        })
    }

    fn facing(faces: &[Face], lit_by: [i32; 3]) -> Option<&Face> {
        faces.iter().find(|face| face.lit_by == lit_by)
    }

    /// The top's corners: north-west, south-west, south-east, north-east.
    fn top(faces: &[Face]) -> [f32; 4] {
        let top = facing(faces, [0, 0, 0]).expect("a top");
        top.corners.map(|[_, y, _]| y + INSET)
    }

    fn assert_heights(found: [f32; 4], expected: [f32; 4]) {
        for (found, expected) in found.into_iter().zip(expected) {
            assert!((found - expected).abs() < 1.0e-5, "{found} not {expected}");
        }
    }

    #[test]
    fn goo_alone_is_flat_and_as_high_as_its_layers() {
        for layers in 1..=8 {
            let faces = among(layers, &[]);
            assert_eq!(faces.len(), 6);
            assert_heights(top(&faces), [f32::from(layers) / 8.0; 4]);
        }
    }

    #[test]
    fn a_corner_is_as_high_as_the_highest_goo_round_it() {
        let faces = among(2, &[([1, 0, 0], Cell::Goo(6))]);
        assert_heights(top(&faces), [0.25, 0.25, 0.75, 0.75]);
        let faces = among(2, &[([-1, 0, -1], Cell::Goo(5)), ([0, 0, 1], Cell::Goo(1))]);
        assert_heights(top(&faces), [0.625, 0.25, 0.25, 0.25]);
    }

    #[test]
    fn neighbours_agree_on_the_corners_they_share() {
        let low = among(1, &[([1, 0, 0], Cell::Goo(7))]);
        let high = among(7, &[([-1, 0, 0], Cell::Goo(1))]);
        let [_, _, south_east, north_east] = top(&low);
        let [north_west, south_west, _, _] = top(&high);
        assert_eq!([south_east, north_east], [south_west, north_west]);
    }

    #[test]
    fn goo_above_a_corner_makes_it_full() {
        let faces = among(1, &[([1, 1, 0], Cell::Goo(1))]);
        assert_heights(top(&faces), [0.125, 0.125, 1.0, 1.0]);
        // Right above, there is no top, and the sides reach all the way up.
        let faces = among(1, &[([0, 1, 0], Cell::Goo(1))]);
        assert_eq!(facing(&faces, [0, 0, 0]), None);
        assert_eq!(facing(&faces, [1, 0, 0]).unwrap().corners[0][1], 1.0);
    }

    #[test]
    fn no_faces_between_goo_nor_against_ice_or_opaque_blocks() {
        assert_eq!(among(8, &AROUND.map(|at| (at, Cell::Goo(8)))), []);
        for cell in [Cell::Ice, Cell::Opaque] {
            let faces = among(8, &AROUND.map(|at| (at, cell)));
            assert_eq!(faces.len(), 1);
            assert!(facing(&faces, [0, 0, 0]).is_some());
        }
    }

    #[test]
    fn faces_look_outwards_and_stay_in_the_cell() {
        for face in among(3, &[([1, 0, 1], Cell::Goo(8))]) {
            let [a, b, c, _] = face.corners;
            let [u, v] = [b, c].map(|to| [0, 1, 2].map(|i| to[i] - a[i]));
            let normal = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let out = match face.lit_by {
                [0, 0, 0] => [0, 1, 0],
                beside => beside,
            };
            let along: f32 = (0..3).map(|i| normal[i] * out[i] as f32).sum();
            assert!(along > 0.0, "{face:?}");
            let uvs = face.uvs.iter().flatten();
            let mut numbers = face.corners.iter().flatten().chain(uvs);
            assert!(numbers.all(|n| (0.0..=1.0).contains(n)), "{face:?}");
        }
    }

    #[test]
    fn faces_are_shaded_by_direction() {
        let faces = among(8, &[]);
        let color = |lit_by| facing(&faces, lit_by).unwrap().color();
        assert_eq!(color([0, 0, 0]), 0xFFFF_FFFF);
        assert_eq!(color([0, -1, 0]), 0xFF80_8080);
        assert_eq!(color([0, 0, 1]), 0xFFCC_CCCC);
        assert_eq!(color([-1, 0, 0]), 0xFF99_9999);
    }
}
