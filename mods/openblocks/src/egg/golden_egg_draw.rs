//! How a golden egg looks (`TileEntityGoldenEggRenderer`, `ModelEgg`): it turns, rises, and in the
//! air has a ghost around it and a star of beams.

use super::golden_egg_stages::Stage;

/// Its boxes: corner, size and place on the texture of 128 by 64, in pixels. Its tip is at 0; the
/// model hangs from the top of the block.
pub const BOXES: [([f32; 3], [f32; 3], [f32; 2]); 6] = [
    ([-2.0, 0.0, -2.0], [4.0, 1.0, 4.0], [0.0, 0.0]),
    ([-3.0, 1.0, -3.0], [6.0, 15.0, 6.0], [0.0, 5.0]),
    ([-4.0, 2.0, -4.0], [8.0, 1.0, 8.0], [0.0, 26.0]),
    ([-5.0, 3.0, -5.0], [10.0, 2.0, 10.0], [0.0, 35.0]),
    ([-6.0, 5.0, -6.0], [12.0, 10.0, 12.0], [40.0, 0.0]),
    ([-7.0, 8.0, -7.0], [14.0, 5.0, 14.0], [40.0, 22.0]),
];
pub const TEXTURE: [f32; 2] = [128.0, 64.0];

/// The blocks it rises.
const HEIGHT: f32 = 5.0;
const SEED: i64 = 432;
const BEAMS: f32 = 60.0;
const OPACITY: f32 = 192.0;

/// What a client keeps of one egg.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    turned: f32,
    risen: f32,
    turning: f32,
    rising: f32,
}

impl Motion {
    pub fn tick(&mut self, stage: Stage) {
        self.turning = 0.9 * self.turning + 0.1 * stage.turn();
        self.turned += self.turning;
        self.rising = 0.9 * self.rising + 0.1 * stage.rise();
        self.risen += self.rising;
    }

    /// The degrees it has turned.
    pub fn turned(&self, partial: f32) -> f32 {
        self.turned + self.turning * partial
    }

    /// The part of its way up.
    pub fn risen(&self, partial: f32) -> f32 {
        self.risen + self.rising * partial
    }
}

/// The blocks an egg that far up is above its place.
pub fn lifted(risen: f32) -> f32 {
    risen * HEIGHT
}

/// The ghost: how far it is moved up, its size, and its strength.
pub fn ghost(risen: f32) -> (f32, f32, f32) {
    let strength = 0.2 + 0.8 * risen;
    (0.1 * risen, 1.5 * strength, strength.clamp(0.0, 1.0))
}

/// A point of the model, turned with it.
pub fn spun([x, y, z]: [f32; 3], degrees: f32) -> [f32; 3] {
    let (sin, cos) = (degrees % 360.0).to_radians().sin_cos();
    [x * cos + z * sin, y, z * cos - x * sin]
}

/// Where a point of the upside-down model is in the world.
pub fn placed([x, y, z]: [f32; 3], pos: [i32; 3], risen: f32) -> [f64; 3] {
    let [left, bottom, back] = pos.map(f64::from);
    [
        left + 0.5 + f64::from(x),
        bottom + 1.0 + f64::from(lifted(risen) - y),
        back + 0.5 - f64::from(z),
    ]
}

/// Java's own random numbers: the star is the same one each time.
struct Random(i64);

impl Random {
    const FACTOR: i64 = 0x5_DEEC_E66D;
    const MASK: i64 = (1 << 48) - 1;

    fn new(seed: i64) -> Self {
        Self((seed ^ Self::FACTOR) & Self::MASK)
    }

    fn float(&mut self) -> f32 {
        let next = self.0.wrapping_mul(Self::FACTOR).wrapping_add(0xB);
        self.0 = next & Self::MASK;
        (self.0 >> 24) as f32 / (1 << 24) as f32
    }
}

type Point = [f32; 3];
/// The columns of a turn.
type Turn = [Point; 3];

const STILL: Turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn turn(by: &Turn, [x, y, z]: Point) -> Point {
    std::array::from_fn(|i| by[0][i] * x + by[1][i] * y + by[2][i] * z)
}

/// `glRotatef`: what is drawn next turns first about `axis`, then as `by`.
fn rotate(by: &Turn, degrees: f32, axis: Point) -> Turn {
    let length = axis.iter().map(|c| c * c).sum::<f32>().sqrt();
    let [x, y, z] = axis.map(|c| c / length);
    let (s, c) = degrees.to_radians().sin_cos();
    let n = 1.0 - c;
    [
        [x * x * n + c, y * x * n + z * s, x * z * n - y * s],
        [x * y * n - z * s, y * y * n + c, y * z * n + x * s],
        [x * z * n + y * s, y * z * n - x * s, z * z * n + c],
    ]
    .map(|column| turn(by, column))
}

/// The star around the egg's middle, in the model's upside-down space: triangles whose first
/// corner is the middle, front sides against the clock.
pub fn star(turned: f32, risen: f32) -> Vec<[Point; 3]> {
    let end = burst(risen);
    let count = ((risen + risen * risen) / 2.0 * BEAMS).clamp(0.0, BEAMS * 2.0);
    let mut random = Random::new(SEED);
    let mut pose = rotate(&STILL, turned * -0.2 % 360.0, [0.5, 1.0, 0.5]);
    let mut triangles = Vec::new();
    for _ in 0..count.ceil() as usize {
        let [x, y, z] = STILL;
        for axis in [x, y, z, x, y] {
            pose = rotate(&pose, random.float() * 360.0, axis);
        }
        pose = rotate(&pose, random.float() * 360.0 + risen * 90.0, z);
        let long = random.float() * 10.0 + 5.0 + end * 10.0;
        let wide = random.float() * 2.0 + 1.0 + end * 2.0;
        let edge = [
            [-0.866 * wide, long, -0.5 * wide],
            [0.866 * wide, long, -0.5 * wide],
            [0.0, long, wide],
        ]
        .map(|corner| turn(&pose, corner));
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            triangles.push([[0.0; 3], edge[a], edge[b]]);
        }
    }
    triangles
}

/// From 0 to 1 over the last fifth of its way up.
fn burst(risen: f32) -> f32 {
    ((risen - 0.8) / 0.2).max(0.0)
}

/// The strength of a beam at its root, 0 to 1.
pub fn beam_strength(risen: f32) -> f32 {
    (OPACITY * (1.0 - burst(risen)) / 255.0).clamp(0.0, 1.0)
}

/// Whether the front of a face with these corners is seen from `eye`.
pub fn faces([a, b, c]: [[f64; 3]; 3], eye: [f64; 3]) -> bool {
    let minus = |p: [f64; 3], q: [f64; 3]| -> [f64; 3] { std::array::from_fn(|i| p[i] - q[i]) };
    let (u, v, to) = (minus(b, a), minus(c, a), minus(eye, a));
    let out = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    out.iter().zip(to).map(|(o, t)| o * t).sum::<f64>() > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rises_five_blocks_in_the_float_and_comes_back() {
        let mut motion = Motion::default();
        for _ in 0..400 {
            motion.tick(Stage::Floating);
        }
        assert!((lifted(motion.risen(0.0)) - 4.9).abs() < 0.05);
        for _ in 0..10 {
            motion.tick(Stage::Falling);
        }
        // The speed changes slowly: it has not come all the way down when it bursts.
        assert!(motion.risen(0.0) > 0.3 && motion.risen(0.0) < 0.7);
    }

    #[test]
    fn one_that_turns_slowly_comes_to_a_degree_a_tick() {
        let mut motion = Motion::default();
        for _ in 0..200 {
            motion.tick(Stage::RotatingSlow);
        }
        assert!((motion.turned(1.0) - motion.turned(0.0) - 1.0).abs() < 1e-3);
        assert_eq!(motion.risen(0.5), 0.0);
        assert_eq!(Motion::default().turned(1.0), 0.0);
    }

    #[test]
    fn the_numbers_are_javas() {
        // new Random(432).nextFloat() is below 1 and the same each time; Random(0)'s is known.
        assert!((Random::new(0).float() - 0.730_967_76).abs() < 1e-6);
        assert!((Random::new(42).float() - 0.727_563_7).abs() < 1e-6);
    }

    #[test]
    fn the_star_grows_to_sixty_beams_and_fades() {
        assert!(star(0.0, 0.0).is_empty());
        assert_eq!(star(0.0, 1.0).len(), 60 * 3);
        assert_eq!(star(30.0, 0.5).len(), 23 * 3);
        assert!((beam_strength(0.5) - 192.0 / 255.0).abs() < 1e-6);
        assert!(beam_strength(1.0) < 1e-6);
        for [middle, a, b] in star(77.0, 0.7) {
            assert_eq!(middle, [0.0; 3]);
            let long = |p: Point| p.iter().map(|c| c * c).sum::<f32>().sqrt();
            assert!(long(a) >= 5.0 && long(a) < 15.4 && long(b) >= 5.0);
        }
    }

    #[test]
    fn a_turn_keeps_lengths_and_goes_against_the_clock() {
        let turned = turn(&rotate(&STILL, 90.0, [0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]);
        assert!(turned[0].abs() < 1e-6 && (turned[1] - 1.0).abs() < 1e-6);
        let first = rotate(&STILL, 90.0, [0.0, 0.0, 1.0]);
        // The later turn is done first, as the original's calls are.
        let both = turn(&rotate(&first, 90.0, [1.0, 0.0, 0.0]), [0.0, 1.0, 0.0]);
        assert!((both[2] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_ghost_is_half_as_big_again_at_the_top() {
        let (up, size, strength) = ghost(1.0);
        assert!((up - 0.1).abs() < 1e-6 && (size - 1.5).abs() < 1e-6 && strength == 1.0);
        assert!((ghost(0.0).1 - 0.3).abs() < 1e-6);
    }

    #[test]
    fn the_tip_is_up_and_goes_up() {
        assert_eq!(placed([0.0; 3], [2, 60, -3], 0.0), [2.5, 61.0, -2.5]);
        assert_eq!(placed([0.0, 1.0, 0.0], [2, 60, -3], 1.0), [2.5, 65.0, -2.5]);
        let [x, _, z] = spun([1.0, 0.0, 0.0], 90.0);
        assert!(x.abs() < 1e-6 && (z + 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_face_shows_its_front_only() {
        let face = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        assert!(faces(face, [0.0, 0.0, 5.0]) && !faces(face, [0.0, 0.0, -5.0]));
    }
}
