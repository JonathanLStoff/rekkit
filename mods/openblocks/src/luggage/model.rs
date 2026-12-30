//! The luggage's model (`ModelLuggage`): a lid, a body and 21 legs, in the original's own frame,
//! where y points down and the ground is at 24.

/// The sheet's size.
pub const SHEET: [f32; 2] = [128.0, 64.0];
/// The ground, in sixteenths below the model's origin.
pub const GROUND: f32 = 24.0;

/// One box of the model, turned about its pivot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cube {
    pub pivot: [f32; 3],
    /// Its low corner, from the pivot.
    pub from: [f32; 3],
    pub size: [f32; 3],
    /// Its place on the sheet.
    pub sheet: [f32; 2],
    /// Radians about x.
    pub pitch: f32,
}

/// The boxes with the legs `walked` far, at `speed` 0 (standing) to 1.
pub fn cubes(walked: f32, speed: f32) -> Vec<Cube> {
    let swing = |phase: f32| phase.cos() * 1.4 * speed;
    let mut cubes = vec![
        Cube {
            pivot: [0.0, 13.0, 4.0],
            from: [-8.0, -2.0, -8.0],
            size: [16.0, 2.0, 8.0],
            sheet: [0.0, 23.0],
            // It opens only: a swing the other way would push it into the body.
            pitch: swing(walked * 0.6662).min(0.0),
        },
        Cube {
            pivot: [0.0, 13.0, 0.0],
            from: [-8.0, 0.0, -4.0],
            size: [16.0, 7.0, 8.0],
            sheet: [0.0, 0.0],
            pitch: 0.0,
        },
    ];
    for x in -3..=3 {
        for z in -1..=1 {
            cubes.push(Cube {
                pivot: [x as f32 * 2.0, 20.0, z as f32 * 2.0],
                from: [-0.5, 0.0, -0.5],
                size: [1.0, 4.0, 1.0],
                sheet: [0.0, 41.0],
                pitch: swing(walked + (x * z) as f32 * 0.6662),
            });
        }
    }
    cubes
}

/// A face: its corners in blocks from the feet (y up, its front towards +z) and their places on
/// the sheet, 0 to 1. Top left, bottom left, bottom right, top right.
pub type Face = ([[f32; 3]; 4], [[f32; 2]; 4]);

impl Cube {
    fn place(&self, corner: [f32; 3]) -> [f32; 3] {
        let [x, y, z] = std::array::from_fn(|i| self.from[i] + self.size[i] * corner[i]);
        let (sin, cos) = self.pitch.sin_cos();
        let (y, z) = (y * cos - z * sin, y * sin + z * cos);
        [
            (x + self.pivot[0]) / 16.0,
            (GROUND - y - self.pivot[1]) / 16.0,
            -(z + self.pivot[2]) / 16.0,
        ]
    }

    pub fn faces(&self) -> [Face; 6] {
        let [w, h, d] = self.size;
        let [u, v] = self.sheet;
        // The corner each face begins at, the way it goes right, whether it lies flat, and its
        // part of the sheet.
        let face = |corners: [[f32; 3]; 4], [left, top, wide, high]: [f32; 4]| {
            let (left, top) = (u + left, v + top);
            let at = |x: f32, y: f32| [x / SHEET[0], y / SHEET[1]];
            let sheet = [
                at(left, top),
                at(left, top + high),
                at(left + wide, top + high),
                at(left + wide, top),
            ];
            (corners.map(|corner| self.place(corner)), sheet)
        };
        let side = |from: [f32; 2], to: [f32; 2]| {
            [
                [from[0], 0.0, from[1]],
                [from[0], 1.0, from[1]],
                [to[0], 1.0, to[1]],
                [to[0], 0.0, to[1]],
            ]
        };
        // Seen from outside, the bottom has its front edge on top.
        let flat = |y: f32| {
            let (far, near) = (1.0 - y, y);
            [[0.0, y, far], [0.0, y, near], [1.0, y, near], [1.0, y, far]]
        };
        [
            face(side([0.0, 1.0], [0.0, 0.0]), [0.0, d, d, h]),
            face(side([0.0, 0.0], [1.0, 0.0]), [d, d, w, h]),
            face(side([1.0, 0.0], [1.0, 1.0]), [d + w, d, d, h]),
            face(side([1.0, 1.0], [0.0, 1.0]), [2.0 * d + w, d, w, h]),
            face(flat(0.0), [d, 0.0, w, d]),
            face(flat(1.0), [d + w, 0.0, w, d]),
        ]
    }
}

/// Blocks between a face and what is drawn over it.
const LIFT: f32 = 0.002;

/// A face moved outwards a little, so that the picture shows it and not the one below.
pub fn lifted(corners: [[f32; 3]; 4]) -> [[f32; 3]; 4] {
    let edge = |to: usize| -> [f32; 3] { std::array::from_fn(|i| corners[to][i] - corners[1][i]) };
    let (up, right) = (edge(0), edge(2));
    let out = [
        right[1] * up[2] - right[2] * up[1],
        right[2] * up[0] - right[0] * up[2],
        right[0] * up[1] - right[1] * up[0],
    ];
    let long = out.iter().map(|c| c * c).sum::<f32>().sqrt().max(1e-9);
    corners.map(|corner| std::array::from_fn(|i| corner[i] + out[i] / long * LIFT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stands_on_the_ground_one_block_wide() {
        let faces: Vec<_> = cubes(0.0, 0.0).iter().flat_map(Cube::faces).collect();
        assert_eq!(faces.len(), 23 * 6);
        let corners = || faces.iter().flat_map(|(corners, _)| corners);
        let range = |i: usize| {
            let all = || corners().map(|corner| corner[i]);
            (
                all().fold(f32::MAX, f32::min),
                all().fold(f32::MIN, f32::max),
            )
        };
        assert_eq!(range(0), (-0.5, 0.5));
        assert_eq!(range(1), (0.0, 13.0 / 16.0));
        assert_eq!(range(2), (-0.25, 0.25));
        let uv = faces.iter().flat_map(|(_, uv)| uv).flatten();
        assert!(uv.into_iter().all(|c| (0.0..=1.0).contains(c)));
    }

    #[test]
    fn the_front_looks_ahead() {
        let body = cubes(0.0, 0.0)[1];
        let (corners, uv) = body.faces()[1];
        assert!(corners.iter().all(|corner| corner[2] == 0.25));
        assert_eq!(corners[0], [-0.5, 11.0 / 16.0, 0.25]);
        assert_eq!(uv[0], [8.0 / 128.0, 8.0 / 64.0]);
    }

    #[test]
    fn a_lifted_face_goes_outwards() {
        let middle = [0.0, 7.5 / 16.0, 0.0];
        let far = |corners: [[f32; 3]; 4]| -> f32 {
            let from =
                |corner: [f32; 3]| (0..3).map(|i| (corner[i] - middle[i]).powi(2)).sum::<f32>();
            corners.map(from).iter().sum()
        };
        for (corners, _) in cubes(0.0, 0.0)[1].faces() {
            assert!(far(lifted(corners)) > far(corners));
        }
    }

    #[test]
    fn the_lid_only_opens() {
        let pitch = |walked: f32| cubes(walked, 1.0)[0].pitch;
        assert_eq!(pitch(0.0), 0.0);
        let half = std::f32::consts::PI / 0.6662;
        assert!((pitch(half) + 1.4).abs() < 1e-4);
        // Turned about its back edge, its front goes up.
        let mut lid = cubes(0.0, 0.0)[0];
        let shut = lid.faces()[1].0[0][1];
        lid.pitch = -0.5;
        assert!(lid.faces()[1].0[0][1] > shut);
    }
}
