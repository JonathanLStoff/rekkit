//! The magnet as a window shows it, and the line it hangs on (`EntityMagnetRenderer`,
//! `ModelCraneBackpack.drawLine`).

use super::draw_backpack::Cube;
use super::smooth::{Step, CLIENT};

pub const SPRITE: &str = "openblocks:models/magnet";
pub const TEXTURE: [f32; 2] = [32.0, 32.0];
/// Three plates, the widest below.
pub const PLATES: [Cube; 3] = [
    ([-3.0, 0.0, -3.0], [6.0, 1.0, 6.0], [0.0, 0.0]),
    ([-2.0, 1.0, -2.0], [4.0, 1.0, 4.0], [0.0, 7.0]),
    ([-1.0, 2.0, -1.0], [2.0, 1.0, 2.0], [0.0, 12.0]),
];
/// Its boxes are made with 16 to a block, and drawn with 8.
const SCALE: f64 = 2.0;
/// So far under the top of the entity the model stands.
const MODEL: f64 = 0.4;

type Quad = ([[f32; 3]; 4], [f32; 4]);

/// The face of a box made with `mirror`, about the middle: the other way round from left to right.
pub fn mirrored(([a, b, c, d], [left, top, right, bottom]): Quad) -> Quad {
    let over = |[x, y, z]: [f32; 3]| [-x, y, z];
    ([d, c, b, a].map(over), [right, top, left, bottom])
}

/// Where a corner of the model (in blocks) is, for a magnet whose top is at `top`.
pub fn placed(corner: [f32; 3], top: [f64; 3]) -> [f64; 3] {
    let [x, y, z] = corner.map(|c| f64::from(c) * SCALE);
    [top[0] + x, top[1] - MODEL + y, top[2] + z]
}

// ---- the way it goes -------------------------------------------------------

/// What hangs on it, as this window shows that: its number, and where the magnet's top belongs over
/// it now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load {
    pub id: u32,
    pub top: [f64; 3],
}

/// The top of a magnet in this window, at the last tick and at this one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub before: [f64; 3],
    pub now: [f64; 3],
    load: Option<u32>,
    /// How far it still is from the place its load gives it.
    off: [f64; 3],
}

impl Shown {
    pub fn new(top: [f64; 3]) -> Self {
        Self {
            before: top,
            now: top,
            load: None,
            off: [0.0; 3],
        }
    }

    /// A tick. An empty magnet follows the server's as the original's does. One with a load is
    /// where the load is seen, or the two would swing against each other: it gets there within
    /// some ticks.
    pub fn follow(self, top: [f64; 3], load: Option<Load>) -> Self {
        /// Further than this it is there at once.
        const FAR: f64 = 8.0;
        let Some(load) = load else {
            return match CLIENT.step(self.now, top) {
                Step::Jump => Self::new(top),
                Step::Move(way) => Self {
                    before: self.now,
                    now: std::array::from_fn(|i| self.now[i] + way[i]),
                    ..Self::new(top)
                },
            };
        };
        let off = if self.load == Some(load.id) {
            self.off
        } else {
            std::array::from_fn(|i| self.now[i] - load.top[i])
        };
        let off = off.map(|c| if c.abs() > FAR { 0.0 } else { c / 2.0 });
        let now: [f64; 3] = std::array::from_fn(|i| load.top[i] + off[i]);
        let is_far = now.iter().zip(self.now).any(|(a, b)| (a - b).abs() > FAR);
        Self {
            before: if is_far { now } else { self.now },
            now,
            load: Some(load.id),
            off,
        }
    }

    pub fn at(&self, part: f32) -> [f64; 3] {
        let part = f64::from(part);
        std::array::from_fn(|i| self.before[i] + (self.now[i] - self.before[i]) * part)
    }
}

// ---- the line's ends -------------------------------------------------------

/// So far under the magnet's top the line ends: beside a player, and before one's own eyes.
pub const UNDER_TOP: f64 = 0.1;
pub const UNDER_TOP_OWN: f64 = 0.05;
/// A player's eyes over the feet: the original counts from there.
const EYES: f64 = 1.62;
/// So far the eyes of one who sneaks go down in the original.
const SNEAKS: f64 = 0.2;

fn ahead(yaw: f32, far: f64) -> [f64; 2] {
    let (sin, cos) = (f64::from(yaw) + 90.0).to_radians().sin_cos();
    [far * cos, far * sin]
}

/// The end of the arm on a player's back. `size` is his own, 1 for most.
pub fn tip(feet: [f64; 3], body: f32, head: f32, sneaks: bool, size: f64) -> [f64; 3] {
    let (up, back, far) = if sneaks {
        (EYES - SNEAKS + 0.7, 0.0, 2.0)
    } else {
        (EYES + 0.65, -0.45, 2.4)
    };
    let ([bx, bz], [hx, hz]) = (ahead(body, back), ahead(head, far));
    [
        feet[0] + (bx + hx) * size,
        feet[1] + up * size,
        feet[2] + (bz + hz) * size,
    ]
}

/// The end of the arm over one's own eyes. The original counts its height from the eyes too.
pub fn own_tip(eyes: [f64; 3], yaw: f32) -> [f64; 3] {
    let [x, z] = ahead(yaw, 1.9);
    [eyes[0] + x, eyes[1] + 0.6, eyes[2] + z]
}

// ---- its dashes ------------------------------------------------------------

/// In pixels of the window, as the original's.
pub const WIDTH: f32 = 2.0;
const DASH: f64 = 5.0;
pub const BLACK: [f32; 3] = [0.0, 0.0, 0.0];
pub const YELLOW: [f32; 3] = [1.0, 1.0, 0.0];
/// More than the diagonal of any window has.
const MOST: usize = 2000;

/// What a picture is made with. The matrices are stored a column after the other.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub at: [f64; 3],
    pub view: [f32; 16],
    pub projection: [f32; 16],
    pub window: [u32; 2],
}

fn times(matrix: &[f32; 16], of: [f64; 4]) -> [f64; 4] {
    std::array::from_fn(|row| {
        (0..4)
            .map(|column| f64::from(matrix[column * 4 + row]) * of[column])
            .sum()
    })
}

/// A piece of the line: from, to, and whether it is a black one.
pub type Dash = ([f64; 3], [f64; 3], bool);

/// The part of a line that is in the picture, in pieces that are all as long in it: the original's
/// graphics card counts pixels. The first is black.
pub fn dashes(from: [f64; 3], to: [f64; 3], eye: &Eye) -> Vec<Dash> {
    const NEAR: f64 = 0.02;
    let seen = |at: [f64; 3]| {
        let [x, y, z] = std::array::from_fn(|i| at[i] - eye.at[i]);
        times(&eye.projection, times(&eye.view, [x, y, z, 1.0]))
    };
    let ends = [seen(from), seen(to)];
    if ends.iter().flatten().any(|c| !c.is_finite()) {
        return Vec::new();
    }
    // What is over 0 is before the eyes and between the picture's edges.
    let inside = |[x, y, _, w]: [f64; 4]| [w - NEAR, w - x, w + x, w - y, w + y];
    let (mut first, mut last) = (0.0_f64, 1.0_f64);
    for (a, b) in inside(ends[0]).into_iter().zip(inside(ends[1])) {
        if a < 0.0 && b < 0.0 {
            return Vec::new();
        }
        let edge = a / (a - b);
        if a < 0.0 {
            first = first.max(edge);
        } else if b < 0.0 {
            last = last.min(edge);
        }
    }
    if first >= last {
        return Vec::new();
    }
    let on_line = |part: f64| std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part);
    let depth = |part: f64| ends[0][3] + (ends[1][3] - ends[0][3]) * part;
    let pixel = |part: f64| {
        let at = |i: usize| ends[0][i] + (ends[1][i] - ends[0][i]) * part;
        [0, 1].map(|i| at(i) / depth(part) * f64::from(eye.window[i]) / 2.0)
    };
    let ([ax, ay], [bx, by]) = (pixel(first), pixel(last));
    let long = (bx - ax).hypot(by - ay);
    let count = ((long / DASH).ceil() as usize).clamp(1, MOST);
    let (near, far) = (depth(first), depth(last));
    // What is even in the picture is not along the line.
    let edge = |dash: usize| {
        let share = (dash as f64 * DASH / long.max(DASH)).min(1.0);
        let along = share * near / ((1.0 - share) * far + share * near);
        on_line(first + (last - first) * if dash >= count { 1.0 } else { along })
    };
    (0..count)
        .map(|dash| (edge(dash), edge(dash + 1), dash % 2 == 0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
    }

    #[test]
    fn the_magnet_is_three_plates_under_its_top() {
        let top = [1.0, 64.5, 2.0];
        let highest = PLATES[2].0[1] + PLATES[2].1[1];
        assert!(near(
            placed([0.0, highest / 16.0, 0.0], top),
            [1.0, 64.475, 2.0]
        ));
        assert!(near(
            placed([3.0 / 16.0, 0.0, 0.0], top),
            [1.375, 64.1, 2.0]
        ));
    }

    #[test]
    fn a_mirrored_face_still_looks_out() {
        let face = [
            [-1.0, 1.0, 1.0],
            [-1.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
        ];
        let (corners, uv) = mirrored((face, [0.0, 0.0, 4.0, 1.0]));
        assert_eq!((corners, uv), (face, [4.0, 0.0, 0.0, 1.0]));
    }

    #[test]
    fn the_arm_ends_ahead_of_the_head_and_behind_the_body() {
        let feet = [0.0, 64.0, 0.0];
        assert!(near(tip(feet, 0.0, 0.0, false, 1.0), [0.0, 66.27, 1.95]));
        // The body looks south, the head west.
        assert!(near(tip(feet, 0.0, 90.0, false, 1.0), [-2.4, 66.27, -0.45]));
        assert!(near(tip(feet, 90.0, 0.0, true, 1.0), [0.0, 66.12, 2.0]));
        assert!(near(tip(feet, 0.0, 0.0, false, 2.0), [0.0, 68.54, 3.9]));
        assert!(near(own_tip([0.0, 65.62, 0.0], 0.0), [0.0, 66.22, 1.9]));
    }

    #[test]
    fn a_magnet_that_takes_something_does_not_jump() {
        let mut magnet = Shown::new([0.0, 5.0, 0.0]);
        let load = |x: f64| Load {
            id: 7,
            top: [x, 4.0, 0.0],
        };
        let mut x = 0.0;
        for _ in 0..20 {
            let last = magnet.now;
            x += 0.2;
            magnet = magnet.follow([9.0, 9.0, 9.0], Some(load(x)));
            assert!(near(magnet.before, last), "{magnet:?}");
        }
        assert!((magnet.now[1] - 4.0).abs() < 1e-5 && (magnet.now[0] - x).abs() < 1e-5);
        // Let go, it goes on from where it is.
        let free = magnet.follow([x, 4.5, 0.0], None);
        assert!(near(free.before, magnet.now) && free.now[1] > 4.0 && free.now[1] < 4.5);
        assert!(near(free.at(1.0), free.now) && near(free.at(0.0), free.before));
        // What was carried far away is there at once, and so is the magnet.
        let carried = magnet.follow([x, 4.5, 0.0], Some(load(x + 700.0)));
        assert!(near(carried.before, carried.now));
        let there = free.follow([500.0, 4.0, 0.0], None);
        assert!(near(there.before, there.now));
    }

    /// Looks along -z with a quarter turn of view, reversed depth.
    fn eye() -> Eye {
        let mut one = [0.0; 16];
        for i in 0..4 {
            one[i * 5] = 1.0;
        }
        let mut projection = [0.0; 16];
        projection[0] = 1.0;
        projection[5] = 1.0;
        projection[11] = -1.0;
        projection[14] = 0.05;
        Eye {
            at: [0.0; 3],
            view: one,
            projection,
            window: [1000, 1000],
        }
    }

    #[test]
    fn dashes_are_as_long_near_as_far() {
        let (from, to) = ([-1.0, 0.0, -10.0], [1.0, 0.5, -2.0]);
        let dashes = dashes(from, to, &eye());
        assert!(near(dashes[0].0, from) && near(dashes[dashes.len() - 1].1, to));
        assert!(dashes[0].2 && !dashes[1].2);
        for (a, b) in dashes.iter().zip(&dashes[1..]) {
            assert!(near(a.1, b.0));
        }
        for (a, b, _) in &dashes[..dashes.len() - 1] {
            let pixel = |at: &[f64; 3]| [at[0], at[1]].map(|c| c / -at[2] * 500.0);
            let ([ax, ay], [bx, by]) = (pixel(a), pixel(b));
            assert!(((bx - ax).hypot(by - ay) - 5.0).abs() < 1e-3);
        }
    }

    #[test]
    fn only_what_is_in_the_picture_has_dashes() {
        let behind = dashes([0.0, 0.0, 5.0], [1.0, 0.0, 2.0], &eye());
        assert!(behind.is_empty());
        let past = dashes([0.0, -3.0, 4.0], [0.0, 0.0, -4.0], &eye());
        assert!(!past.is_empty() && past.len() <= 201, "{}", past.len());
        assert!(past.iter().all(|(a, b, _)| a[2] < 0.0 && b[2] < 0.0));
        let point = dashes([0.0, 0.0, -4.0], [0.0, 0.0, -4.0], &eye());
        assert_eq!(point.len(), 1);
        assert!(dashes([f64::NAN; 3], [0.0; 3], &eye()).is_empty());
    }
}
