//! The flying eye as it is drawn (`EntityGoldenEyeRenderer`): its picture, a sixth of a block wide
//! and a sixteenth of that thick, as the game drew an item in a hand.

use crate::maps::cartographer_draw::Face;

const SCALE: f32 = 1.0 / 6.0;
const THICK: f32 = 0.0625;
/// The part of the picture that is drawn, in pixels both ways.
const FIRST: f32 = 2.0;
const PIXELS: u8 = 13;

/// Its faces around its place, with their parts of the picture in sixteenths. `turned` is its yaw
/// and pitch in degrees: its front, where the picture is mirrored, goes ahead.
pub fn faces(turned: [f32; 2]) -> Vec<Face> {
    let last = FIRST + f32::from(PIXELS);
    let mut faces = Vec::with_capacity(2 + 4 * usize::from(PIXELS));
    // The corners in the order top left, bottom left, bottom right, top right.
    let front = [[0., 1., 0.], [0., 0., 0.], [1., 0., 0.], [1., 1., 0.]];
    let back = [
        [1., 1., -THICK],
        [1., 0., -THICK],
        [0., 0., -THICK],
        [0., 1., -THICK],
    ];
    faces.push((front, [last, FIRST, FIRST, last]));
    faces.push((back, [FIRST, FIRST, last, last]));
    // The rims: each has the colour of the pixels it belongs to.
    for pixel in 0..PIXELS {
        let low = f32::from(pixel) / f32::from(PIXELS);
        let high = f32::from(pixel + 1) / f32::from(PIXELS);
        let middle = last - f32::from(pixel) - 0.5;
        let column = [middle, FIRST, middle, last];
        let left = [
            [low, 1., -THICK],
            [low, 0., -THICK],
            [low, 0., 0.],
            [low, 1., 0.],
        ];
        let right = [
            [high, 1., 0.],
            [high, 0., 0.],
            [high, 0., -THICK],
            [high, 1., -THICK],
        ];
        faces.extend([(left, column), (right, column)]);
        let row = [last, middle, FIRST, middle];
        let upper = [
            [0., high, -THICK],
            [0., high, 0.],
            [1., high, 0.],
            [1., high, -THICK],
        ];
        let lower = [
            [0., low, 0.],
            [0., low, -THICK],
            [1., low, -THICK],
            [1., low, 0.],
        ];
        faces.extend([(upper, row), (lower, row)]);
    }
    for (corners, _) in &mut faces {
        *corners = corners.map(|corner| placed(corner, turned));
    }
    faces
}

fn placed([x, y, z]: [f32; 3], [yaw, pitch]: [f32; 2]) -> [f32; 3] {
    let [x, y, z] = [(x - 0.5) * SCALE, (y - 0.5) * SCALE, z * SCALE];
    let (sin, cos) = pitch.to_radians().sin_cos();
    let [y, z] = [y * cos - z * sin, y * sin + z * cos];
    let (sin, cos) = yaw.to_radians().sin_cos();
    [x * cos + z * sin, y, z * cos - x * sin]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out((corners, _): &Face) -> [f32; 3] {
        let way = |a: [f32; 3], b: [f32; 3]| -> [f32; 3] { std::array::from_fn(|i| b[i] - a[i]) };
        let ([ax, ay, az], [bx, by, bz]) =
            (way(corners[0], corners[1]), way(corners[1], corners[2]));
        let across = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
        let long = across.iter().map(|part| part * part).sum::<f32>().sqrt();
        across.map(|part| (part / long * 100.0).round() / 100.0 + 0.0)
    }

    #[test]
    fn its_front_goes_ahead() {
        for (turned, ahead) in [
            ([0.0, 0.0], [0.0, 0.0, 1.0]),
            ([90.0, 0.0], [1.0, 0.0, 0.0]),
            ([180.0, 0.0], [0.0, 0.0, -1.0]),
            ([0.0, 90.0], [0.0, -1.0, 0.0]),
        ] {
            let faces = faces(turned);
            assert_eq!(out(&faces[0]), ahead, "{turned:?}");
            assert_eq!(out(&faces[1]), ahead.map(|part| 0.0 - part), "{turned:?}");
        }
    }

    #[test]
    fn every_rim_looks_outwards_and_shows_its_own_pixel() {
        let faces = faces([0.0; 2]);
        assert_eq!(faces.len(), 54);
        for rims in faces[2..].chunks(4) {
            let sides = [
                [-1.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, -1.0, 0.0],
            ];
            for (rim, side) in rims.iter().zip(sides) {
                assert_eq!(out(rim), side);
            }
        }
        // The lowest row of the picture is the lowest rim, the last column the one on the left.
        assert_eq!(faces[2].1, [14.5, 2.0, 14.5, 15.0]);
        assert_eq!(faces[5].1, [15.0, 14.5, 2.0, 14.5]);
    }

    #[test]
    fn it_is_a_sixth_of_a_block() {
        let all = faces([0.0; 2]);
        let ends = |axis: usize| {
            let parts = all.iter().flat_map(|(corners, _)| corners.map(|c| c[axis]));
            parts.fold((f32::MAX, f32::MIN), |(low, high), c| {
                (low.min(c), high.max(c))
            })
        };
        let is = |(low, high): (f32, f32), from: f32, to: f32| {
            (low - from).abs() < 1e-6 && (high - to).abs() < 1e-6
        };
        assert!(is(ends(0), -1.0 / 12.0, 1.0 / 12.0));
        assert!(is(ends(1), -1.0 / 12.0, 1.0 / 12.0));
        assert!(is(ends(2), -1.0 / 96.0, 0.0));
    }
}
