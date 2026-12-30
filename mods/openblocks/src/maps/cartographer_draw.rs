//! How the cartographer looks (`ModelCartographer`, `EntityCartographerRenderer`): its body, the
//! ender eye it carries, and what it shows to a player who looks at it.

use super::builder::Bits;
use super::mapping::side;

/// Corners in blocks: top left, bottom left, bottom right, top right as seen from the front.
pub type Corners = [[f32; 3]; 4];
/// A face and its part of the picture: left, top, right, bottom in sixteenths of it.
pub type Face = (Corners, [f32; 4]);

/// Where the eye is, over the feet.
const EYE_AT: [f32; 3] = [0.0, 0.25, 0.0];
/// Its size: it is a picture that is a little thick.
const EYE_SIZE: [f32; 3] = [0.1875, 0.1875, 0.0625];
/// The pixels of the eye's picture that are drawn, along a side, and those left out before them.
const PIXELS: usize = 13;
const LEFT_OUT: f32 = 2.0;
const THICK: f32 = 0.5;
/// The sheet of the body has 32 pixels a side.
const SHEET: f32 = 32.0;

// ---- the eye's way ---------------------------------------------------------

/// Where the eye looks, in radians. Each window has its own.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Eye {
    pub yaw: f32,
    pub pitch: f32,
    target: [f32; 2],
}

impl Eye {
    /// `updateEye`, once a picture. The original's sign is kept: the eye turns away from its
    /// target, faster and faster, until it is half a turn from it, and then begins slowly again.
    /// `random` is from 0 to 1.
    pub fn frame(&mut self, mut random: impl FnMut() -> f32) {
        use std::f32::consts::{PI, TAU};
        let [yaw, pitch] = self.target;
        let off = [(yaw - self.yaw) % PI, (pitch - self.pitch) % PI];
        if off[0].abs() + off[1].abs() < 1e-4 {
            let pitch = random() * TAU;
            self.target = [random() * TAU, pitch];
        } else {
            self.yaw -= off[0] / 50.0;
            self.pitch -= off[1] / 50.0;
        }
    }
}

// ---- the model -------------------------------------------------------------

/// How far away it is still drawn: 64 times its size, as the original's game does it.
pub const SEEN_FROM: f64 = 12.8;

/// All of it about its feet, turned as its eye is: what has the sheet's picture, and what has the
/// ender eye's.
pub fn model(look: &Eye) -> [Vec<Face>; 2] {
    let mut sheet = body();
    sheet.extend(holder().into_iter().map(|(corners, part)| {
        let turned = corners.map(|corner| about_y(corner, look.yaw));
        (turned, part)
    }));
    let (sin, cos) = look.pitch.sin_cos();
    let eye = eye().into_iter().map(|(corners, part)| {
        let placed = corners.map(|corner| {
            let [x, y, z] = [0, 1, 2].map(|i| corner[i] * EYE_SIZE[i]);
            let nodded = [x, y * cos - z * sin, y * sin + z * cos];
            let turned = about_y(nodded, look.yaw + std::f32::consts::FRAC_PI_2);
            [0, 1, 2].map(|i| turned[i] + EYE_AT[i])
        });
        (placed, part)
    });
    [sheet, eye.collect()]
}

fn about_y([x, y, z]: [f32; 3], turn: f32) -> [f32; 3] {
    let (sin, cos) = turn.sin_cos();
    [x * cos + z * sin, y, z * cos - x * sin]
}

/// How bright a face is by the way it looks, as the game's two lamps shine on entities.
pub fn shade(corners: &Corners) -> f32 {
    const LAMPS: [[f32; 3]; 2] = [[0.2, 1.0, -0.7], [-0.2, 1.0, 0.7]];
    let way = |from: [f32; 3], to: [f32; 3]| [0, 1, 2].map(|i| to[i] - from[i]);
    let ([ax, ay, az], [bx, by, bz]) = (way(corners[0], corners[1]), way(corners[1], corners[2]));
    let front = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
    let long = |of: [f32; 3]| of.iter().map(|part| part * part).sum::<f32>().sqrt();
    let lit = LAMPS.map(|lamp| {
        let along: f32 = (0..3).map(|i| lamp[i] * front[i]).sum();
        (along / (long(lamp) * long(front)).max(1e-9)).max(0.0)
    });
    (0.4 + 0.6 * (lit[0] + lit[1])).min(1.0)
}

/// The part that stands still.
fn body() -> Vec<Face> {
    cube([-2.5, -1.5, -2.5], [5.0, 2.0, 5.0], [0.0, 0.0]).to_vec()
}

/// The part that turns with the eye, and holds it.
fn holder() -> Vec<Face> {
    let parts = [
        cube([-1.5, 0.5, -1.5], [3.0, 1.0, 3.0], [0.0, 7.0]),
        cube([-0.5, 0.5, -2.5], [1.0, 4.0, 1.0], [0.0, 11.0]),
        cube([-0.5, 0.5, 1.5], [1.0, 4.0, 1.0], [4.0, 11.0]),
    ];
    parts.concat()
}

/// A `ModelBox`, in sixteenths of a block, whose picture begins at `sheet`. It is not turned upside
/// down as a mob's is.
fn cube(from: [f32; 3], size: [f32; 3], [u, v]: [f32; 2]) -> [Face; 6] {
    let [w, h, d] = size;
    let face = |corners: Corners, part: [f32; 4]| {
        let corners = corners.map(|corner| {
            let at = |i: usize| (from[i] + size[i] * corner[i]) / 16.0;
            [at(0), at(1), at(2)]
        });
        let [left, top, right, bottom] = part;
        let part = [u + left, v + top, u + right, v + bottom];
        (corners, part.map(|edge| edge * 16.0 / SHEET))
    };
    let side = |[x, z]: [f32; 2], [to_x, to_z]: [f32; 2]| {
        [
            [x, 0.0, z],
            [x, 1.0, z],
            [to_x, 1.0, to_z],
            [to_x, 0.0, to_z],
        ]
    };
    let flat = |y: f32| {
        let z = 1.0 - y;
        [
            [0.0, y, z],
            [0.0, y, 1.0 - z],
            [1.0, y, 1.0 - z],
            [1.0, y, z],
        ]
    };
    let high = d + h;
    [
        face(side([1.0, 0.0], [1.0, 1.0]), [d + w, d, d + w + d, high]),
        face(side([0.0, 1.0], [0.0, 0.0]), [0.0, d, d, high]),
        face(flat(0.0), [d, 0.0, d + w, d]),
        face(flat(1.0), [d + w, d, d + w + w, 0.0]),
        face(side([0.0, 0.0], [1.0, 0.0]), [d, d, d + w, high]),
        face(
            side([1.0, 1.0], [0.0, 1.0]),
            [d + w + d, d, d + w + d + w, high],
        ),
    ]
}

/// The eye's picture with its thickness (`ItemRenderer.renderItemIn2D`), 1 wide and high about the
/// middle, before it is turned and made small.
fn eye() -> Vec<Face> {
    const HALF: f32 = 0.5;
    let count = PIXELS as f32;
    let (first, last) = (LEFT_OUT, LEFT_OUT + count);
    let (front, back) = (0.0, -THICK);
    let mut faces = vec![
        (
            [
                [-HALF, HALF, front],
                [-HALF, -HALF, front],
                [HALF, -HALF, front],
                [HALF, HALF, front],
            ],
            [last, first, first, last],
        ),
        (
            [
                [HALF, HALF, back],
                [HALF, -HALF, back],
                [-HALF, -HALF, back],
                [-HALF, HALF, back],
            ],
            [first, first, last, last],
        ),
    ];
    for pixel in 0..PIXELS {
        let at = pixel as f32;
        let (low, high) = (at / count - HALF, (at + 1.0) / count - HALF);
        let edge = last - at;
        let across = [edge - 0.6, first, edge - 0.4, last];
        let along = [last, edge - 0.6, first, edge - 0.4];
        faces.extend([
            (upright(low, back, front), across),
            (upright(high, front, back), across),
            (lying(high, back, front), along),
            (lying(low, front, back), along),
        ]);
    }
    faces
}

fn upright(x: f32, from: f32, to: f32) -> Corners {
    [[x, 0.5, from], [x, -0.5, from], [x, -0.5, to], [x, 0.5, to]]
}

fn lying(y: f32, from: f32, to: f32) -> Corners {
    [[-0.5, y, from], [-0.5, y, to], [0.5, y, to], [0.5, y, from]]
}

// ---- what it shows ---------------------------------------------------------

/// The way it shows its picture, in quarters: towards a player who looks along `yaw`.
pub fn quarter(yaw: f32) -> u8 {
    ((f64::from(yaw) * 4.0 / 360.0 + 0.5).floor() as i64 & 3) as u8
}

/// The turn about y for it, in degrees.
fn turn(quarter: u8) -> f32 {
    f32::from(quarter & 3) * -90.0
}

/// The picture hangs a little lower than the feet.
const LOWER: f32 = -0.03;
/// How far before it the picture is, and half of its side.
const FAR: f32 = 0.3;
const HALF: f32 = 0.125;
/// The text stands before the picture.
const TEXT_FAR: f32 = -FAR - 5e-4;
/// The picture is 16 of these wide.
const UNIT: f32 = 1.0 / 64.0;
/// Its edge that the text leaves free.
const MARGIN: f32 = 2.0;

/// The picture while it does not map.
pub fn base() -> Face {
    (square(HALF, -FAR), [8.0, 8.0, 0.0, 16.0])
}

/// A square before it, as a player sees it who looks at it along +z: x grows to the left.
fn square(half: f32, z: f32) -> Corners {
    [
        [half, half, z],
        [half, -half, z],
        [-half, -half, z],
        [-half, half, z],
    ]
}

/// Where the text begins, x and y, and its size, for one that is `width` wide.
fn text_place(width: f32) -> ([f32; 2], f32) {
    let start = HALF - MARGIN * UNIT;
    let scale = ((16.0 - 2.0 * MARGIN) / width.max(1.0)).min(0.5);
    ([start, start], scale * UNIT)
}

/// The rows of the game's own letters, from the top, five dots wide; the leftmost is the highest bit.
fn letter(letter: char) -> [u8; 8] {
    match letter {
        '0' => [14, 17, 19, 21, 25, 17, 14, 0],
        '1' => [4, 12, 4, 4, 4, 4, 31, 0],
        '2' => [14, 17, 1, 6, 8, 17, 31, 0],
        '3' => [14, 17, 1, 6, 1, 17, 14, 0],
        '4' => [3, 5, 9, 17, 31, 1, 1, 0],
        '5' => [31, 16, 30, 1, 1, 17, 14, 0],
        '6' => [6, 8, 16, 30, 17, 17, 14, 0],
        '7' => [31, 17, 1, 2, 4, 4, 4, 0],
        '8' => [14, 17, 17, 14, 17, 17, 14, 0],
        '9' => [14, 17, 17, 15, 1, 2, 12, 0],
        '-' => [0, 0, 0, 31, 0, 0, 0, 0],
        ',' => [0, 0, 0, 0, 0, 16, 16, 16],
        _ => [0; 8],
    }
}

/// How far the next letter is.
fn advance(letter: char) -> f32 {
    if letter == ',' {
        2.0
    } else {
        6.0
    }
}

/// The middle of a map that would begin here, in black on the picture. The world has no letters
/// that lie flat, so each run of dots is a face.
pub fn text(middle: [i32; 2]) -> Vec<Plain> {
    let text = format!("{},{}", middle[0], middle[1]);
    let ([left, top], scale) = text_place(text.chars().map(advance).sum());
    let mut faces = Vec::new();
    let mut from = 0.0;
    for one in text.chars() {
        for (row, dots) in (0_u8..).zip(letter(one)) {
            let is_dot = |at: u8| at < 5 && dots & 16 >> at != 0;
            let mut at = 0;
            while at < 5 {
                let end = (at..=5).find(|at| !is_dot(*at)).unwrap_or(5);
                if end > at {
                    let [begin, end] = [at, end].map(|x| left - scale * (from + f32::from(x)));
                    let [high, low] = [row, row + 1].map(|y| top - scale * f32::from(y));
                    let corners = [[begin, high], [begin, low], [end, low], [end, high]];
                    faces.push((corners.map(|[x, y]| [x, y, TEXT_FAR]), BLACK));
                }
                at = end + 1;
            }
        }
        from += advance(one);
    }
    faces
}

/// A plain face and its colour, alpha first.
pub type Plain = (Corners, u32);

const WHITE: u32 = 0xFFFF_FFFF;
const BLACK: u32 = 0xFF00_0000;
/// An eighth of cyan.
const CONE: u32 = 0x2000_FFFF;
const DONE: u32 = 0xFF00_FF19;
const LEFT: u32 = 0xFF00_600B;

/// The beam that throws the picture: a small square in it and its four sides.
pub fn beam() -> Vec<Plain> {
    const START: f32 = 0.075;
    // Where the beam goes through the eye's edge.
    const CUT: f32 = 0.15625;
    let small = HALF * (CUT - START) / (FAR - START);
    let mut faces = vec![(square(small, -CUT - 1e-4), WHITE)];
    let rim = square(HALF, -FAR);
    for (at, corner) in rim.into_iter().enumerate() {
        let next = rim[(at + 1) % 4];
        faces.push(([[0.0, 0.0, -START], corner, next, next], CONE));
    }
    faces
}

/// The chunks of a map, green those that are drawn. A row is a line of chunks along z, the rows
/// follow each other along x.
pub fn chunks(done: &Bits) -> Vec<Plain> {
    const SIZE: f32 = 0.16;
    let side = side(done);
    let cell = SIZE / side.max(1) as f32;
    let mut faces = Vec::new();
    for row in 0..side {
        let is_done = |column: usize| done.is_set(row * side + column);
        let mut from = 0;
        while from < side {
            // Neighbours of one colour are one face: a map has up to 4096 of them.
            let same = |column: &usize| is_done(*column) == is_done(from);
            let to = from + (from..side).take_while(same).count();
            let [left, right] = [from, to].map(|column| SIZE / 2.0 - column as f32 * cell);
            let [top, bottom] = [row, row + 1].map(|row| SIZE / 2.0 - row as f32 * cell);
            let corners = [[left, top], [left, bottom], [right, bottom], [right, top]];
            let colour = if is_done(from) { DONE } else { LEFT };
            faces.push((corners.map(|[x, y]| [x, y, -FAR]), colour));
            from = to;
        }
    }
    faces
}

/// Corners about the cartographer in the world, for one whose feet are at `feet`.
pub fn placed(corners: Corners, feet: [f64; 3], quarter: u8) -> [[f64; 3]; 4] {
    let turn = turn(quarter).to_radians();
    let turned = corners.map(|[x, y, z]| about_y([x, y + LOWER, z], turn));
    at(turned, feet)
}

/// Corners about its feet in the world.
pub fn at(corners: Corners, feet: [f64; 3]) -> [[f64; 3]; 4] {
    corners.map(|corner| [0, 1, 2].map(|i| feet[i] + f64::from(corner[i])))
}

#[cfg(test)]
mod tests {
    use super::super::builder::Bits;
    use super::*;

    /// The way a face looks.
    fn front(corners: &Corners) -> [f32; 3] {
        let way = |from: [f32; 3], to: [f32; 3]| [0, 1, 2].map(|i| to[i] - from[i]);
        let ([ax, ay, az], [bx, by, bz]) =
            (way(corners[0], corners[1]), way(corners[1], corners[2]));
        [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
    }

    fn middle(corners: &Corners) -> [f32; 3] {
        [0, 1, 2].map(|i| corners.iter().map(|corner| corner[i]).sum::<f32>() / 4.0)
    }

    #[test]
    fn every_face_of_a_box_looks_outwards() {
        for faces in [body(), holder()[..6].to_vec()] {
            assert_eq!(faces.len(), 6);
            let all: Vec<_> = faces.iter().map(|(corners, _)| middle(corners)).collect();
            let centre = [0, 1, 2].map(|i| all.iter().map(|at| at[i]).sum::<f32>() / 6.0);
            for ((corners, _), at) in faces.iter().zip(&all) {
                let front = front(corners);
                let out: f32 = (0..3).map(|i| front[i] * (at[i] - centre[i])).sum();
                assert!(out > 0.0, "{corners:?}");
            }
        }
    }

    #[test]
    fn the_model_has_the_sizes_of_the_original() {
        let edge = |faces: &[Face], i: usize, pick: fn(f32, f32) -> f32| {
            let corners = faces.iter().flat_map(|(corners, _)| corners);
            corners
                .map(|corner| corner[i] * 16.0)
                .reduce(pick)
                .unwrap_or(0.0)
        };
        let size = |faces: &[Face]| {
            [0, 1, 2].map(|i| [edge(faces, i, f32::min), edge(faces, i, f32::max)])
        };
        assert_eq!(size(&body()), [[-2.5, 2.5], [-1.5, 0.5], [-2.5, 2.5]]);
        assert_eq!(size(&holder()), [[-1.5, 1.5], [0.5, 4.5], [-2.5, 2.5]]);
        // The green side of the body, two pixels high under its top.
        assert_eq!(body()[4].1, [2.5, 2.5, 5.0, 3.5]);
        assert!(holder()
            .iter()
            .all(|(_, part)| part.iter().all(|edge| (0.0..=16.0).contains(edge))));
    }

    #[test]
    fn the_eye_is_thin_and_closed() {
        let faces = eye();
        assert_eq!(faces.len(), 2 + 4 * PIXELS);
        for (corners, part) in &faces {
            assert!(corners
                .iter()
                .all(|corner| (-0.5..=0.0).contains(&corner[2])));
            assert!(part.iter().all(|edge| (2.0..=15.0).contains(edge)));
        }
        assert_eq!(front(&faces[0].0), [0.0, 0.0, 1.0]);
        assert_eq!(front(&faces[1].0), [0.0, 0.0, -1.0]);
    }

    #[test]
    fn the_eye_turns_away_from_its_target() {
        let mut eye = Eye::default();
        eye.frame(|| 0.25);
        assert_eq!((eye.yaw, eye.pitch), (0.0, 0.0));
        eye.frame(|| panic!("it has a target"));
        let first = eye.yaw;
        assert!((first + std::f32::consts::FRAC_PI_2 / 50.0).abs() < 1e-6);
        eye.frame(|| panic!("it has a target"));
        assert!(eye.yaw - first < first);
        (0..10_000).for_each(|_| eye.frame(|| 0.5));
        assert!(eye.yaw.is_finite() && eye.yaw < -10.0);
    }

    #[test]
    fn it_shows_its_picture_to_the_player() {
        for (yaw, quarter_is, towards) in [
            (0.0, 0, [0.0, -1.0]),
            (90.0, 1, [1.0, 0.0]),
            (180.0, 2, [0.0, 1.0]),
            (-90.0, 3, [-1.0, 0.0]),
            (44.0, 0, [0.0, -1.0]),
            (-400.0, 0, [0.0, -1.0]),
        ] {
            let quarter = quarter(yaw);
            assert_eq!(quarter, quarter_is, "{yaw}");
            let (corners, _) = base();
            let corners = placed(corners, [10.0, 64.0, -5.0], quarter);
            let at = |i: usize| corners.iter().map(|corner| corner[i]).sum::<f64>() / 4.0;
            assert!((at(0) - 10.0 - towards[0] * 0.3).abs() < 1e-5, "{yaw}");
            assert!((at(2) + 5.0 - towards[1] * 0.3).abs() < 1e-5, "{yaw}");
            assert!((at(1) - 63.97).abs() < 1e-5);
        }
    }

    #[test]
    fn a_text_fits_in_twelve_of_sixteen() {
        assert_eq!(text_place(10.0), ([0.09375, 0.09375], 0.5 / 64.0));
        assert_eq!(text_place(48.0).1, 0.25 / 64.0);
        assert!(text_place(0.0).1 > 0.0);
    }

    #[test]
    fn the_letters_run_from_the_players_left() {
        let faces = text([-16, 7]);
        let (left, right) = (faces[0].0[0], faces[faces.len() - 1].0[2]);
        assert!(left[0] > right[0]);
        for (corners, colour) in &faces {
            assert_eq!(*colour, BLACK);
            // Within the picture, whose edge is an eighth away.
            assert!(corners
                .iter()
                .all(|c| c[0].abs() < 0.125 && c[1].abs() < 0.125));
        }
        let wide = text([-1_874_512, 29_999_984]);
        assert!(wide
            .iter()
            .all(|(corners, _)| corners.iter().all(|c| c[0].abs() < 0.125)));
        // A minus is one face, a comma three.
        assert_eq!(
            text([-1, 1]).len(),
            1 + 2 * text([1, 1]).len().div_euclid(2) + 1
        );
    }

    #[test]
    fn the_eye_stands_over_the_body_and_nods() {
        let [sheet, eye] = model(&Eye::default());
        assert_eq!((sheet.len(), eye.len()), (24, 54));
        let centre = |faces: &[Face]| {
            let all = faces.iter().map(|(corners, _)| middle(corners)[1]);
            all.sum::<f32>() / faces.len() as f32
        };
        assert!((centre(&eye) - 0.25).abs() < 1e-3);
        let look = Eye {
            pitch: std::f32::consts::FRAC_PI_2,
            ..Eye::default()
        };
        let [_, lying] = model(&look);
        assert!(lying[0]
            .0
            .iter()
            .all(|corner| (corner[1] - 0.25).abs() < 1e-3));
    }

    #[test]
    fn light_comes_from_above() {
        let shades: Vec<_> = body().iter().map(|(corners, _)| shade(corners)).collect();
        // East, west, down, up, north, south.
        assert!(shades[2] < shades[0] && shades[0] < shades[4] && shades[4] < shades[3]);
        assert!((shades[2] - 0.4).abs() < 1e-6 && (shades[3] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_beam_is_a_square_and_four_sides() {
        let beam = beam();
        assert_eq!(beam.len(), 5);
        assert!((beam[0].0[0][0] - 0.045_138_89).abs() < 1e-6);
        assert!((beam[0].0[0][2] + 0.15635).abs() < 1e-6);
    }

    #[test]
    fn the_chunks_are_one_face_for_each_run() {
        let mut done = Bits::new(0);
        assert_eq!(chunks(&done).len(), 4);
        [4, 5, 7].into_iter().for_each(|bit| done.set(bit));
        let faces = chunks(&done);
        assert_eq!(faces.len(), 6);
        let (corners, colour) = faces[1];
        assert_eq!(colour, DONE);
        // The second row, from its left edge to its middle.
        let [x, y, _] = corners[0];
        assert!((x - 0.08).abs() < 1e-6 && (y - 0.04).abs() < 1e-6);
        let [x, y, _] = corners[2];
        assert!(x.abs() < 1e-6 && y.abs() < 1e-6);
        assert!(chunks(&Bits::default()).is_empty());
        assert_eq!(chunks(&Bits::new(4)).len(), 64);
    }
}
