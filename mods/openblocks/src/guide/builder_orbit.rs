//! The three small cubes that circle in a builder guide (`TileEntityBuilderGuideRenderer`).

/// How far from the middle of the block each one is.
const RADIUS: f64 = 0.4;
const HALF: f64 = 0.03;
/// 0xRRGGBB: 6, 35, 32.
pub const COLOUR: u32 = 0x0006_2320;

/// Speed and start of the turn around the upright axis, then of the tilt.
const CUBES: [[f64; 4]; 3] = [
    [0.0413, 0.5423, 0.0765, 0.4241],
    [0.0543, 0.1295, 0.0914, 0.6532],
    [0.0624, 0.6243, 0.0351, 0.7635],
];

/// The turn and the tilt of each cube in degrees, `time` in ticks.
fn angles(time: f64) -> [[f64; 2]; 3] {
    CUBES.map(|[speed, start, tilting, tilt]| {
        [
            360.0 * (speed * time + start).sin(),
            360.0 * (tilting * time + tilt).sin(),
        ]
    })
}

/// A point turned around z by the tilt and then around y, as `glRotatef` does both.
fn turned([x, y, z]: [f64; 3], [theta, phi]: [f64; 2]) -> [f64; 3] {
    let (sin, cos) = phi.to_radians().sin_cos();
    let (x, y) = (x * cos - y * sin, x * sin + y * cos);
    let (sin, cos) = theta.to_radians().sin_cos();
    [x * cos + z * sin, y, z * cos - x * sin]
}

/// The corners of a cube's faces, each from its top left on, seen from outside.
const FACES: [[[f64; 3]; 4]; 6] = [
    [
        [-1.0, 1.0, 1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
    ],
    [
        [1.0, 1.0, -1.0],
        [1.0, -1.0, -1.0],
        [-1.0, -1.0, -1.0],
        [-1.0, 1.0, -1.0],
    ],
    [
        [1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
    ],
    [
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ],
    [
        [-1.0, 1.0, -1.0],
        [-1.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0],
    ],
    [
        [-1.0, -1.0, 1.0],
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, -1.0, 1.0],
    ],
];

/// The faces of the three cubes in the block, 0 to 1 on each axis.
pub fn faces(time: f64) -> impl Iterator<Item = [[f32; 3]; 4]> {
    angles(time).into_iter().flat_map(|angles| {
        FACES.map(|face| {
            face.map(|[x, y, z]| {
                let at = [RADIUS + x * HALF, y * HALF, z * HALF];
                turned(at, angles).map(|v| (v + 0.5) as f32)
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cube_stays_on_its_ball() {
        for tick in 0..2000 {
            for angles in angles(f64::from(tick) * 0.7) {
                let middle = turned([RADIUS, 0.0, 0.0], angles);
                let distance = middle.iter().map(|v| v * v).sum::<f64>().sqrt();
                assert!((distance - RADIUS).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn turns_go_the_way_of_the_original() {
        let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9);
        // A quarter around y takes east to north, around z east to up.
        assert!(near(turned([1.0, 0.0, 0.0], [90.0, 0.0]), [0.0, 0.0, -1.0]));
        assert!(near(turned([1.0, 0.0, 0.0], [0.0, 90.0]), [0.0, 1.0, 0.0]));
        // The tilt is done first.
        assert!(near(turned([1.0, 0.0, 0.0], [90.0, 90.0]), [0.0, 1.0, 0.0]));
    }

    #[test]
    fn three_cubes_of_six_faces_in_the_block() {
        let all: Vec<_> = faces(123.4).collect();
        assert_eq!(all.len(), 18);
        assert!(all
            .iter()
            .flatten()
            .flatten()
            .all(|v| (0.0..=1.0).contains(v)));
    }
}
