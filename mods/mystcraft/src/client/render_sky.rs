use crate::age::spec::{Body, Celestial, Sky};
use crate::world::sky::{sample, time_of_day, DAY};
use std::f32::consts::PI;
use std::sync::OnceLock;

const DISTANCE: f32 = 100.0;
const SUN_HALF: f32 = 6.0;
const MOON_HALF: f32 = 4.5;
const MOON_PHASE_DAYS: f32 = 8.0;
const MOON_DARK_SIDE: f32 = 0.15;
const STAR_COUNT: usize = 180;
const STAR_SEED: u64 = 0x5EED_0F5C_A1E5;
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const BANDS: [[f32; 3]; 6] = [
    [1.0, 0.1, 0.1],
    [1.0, 0.55, 0.1],
    [1.0, 1.0, 0.2],
    [0.2, 0.9, 0.2],
    [0.2, 0.5, 1.0],
    [0.6, 0.3, 0.9],
];
const ARC_SEGMENTS: usize = 24;
const ARC_THICKNESS: f32 = 3.0;
const RAINBOW_ALPHA: f32 = 0.6;

static STARS: OnceLock<Vec<([f32; 3], f32)>> = OnceLock::new();

#[derive(Debug, Clone, PartialEq)]
pub struct Quad {
    pub corners: [[f32; 3]; 4],
    pub colour: [f32; 3],
    pub alpha: f32,
}

pub fn progress(time: i64, c: &Celestial) -> f32 {
    let period = DAY * c.wavelength.max(f32::EPSILON);
    ((time as f32 + c.phase) / period).rem_euclid(1.0)
}

pub fn direction(progress: f32, angle_deg: f32) -> [f32; 3] {
    let theta = (progress - 0.25) * std::f32::consts::TAU;
    let (sin_a, cos_a) = angle_deg.to_radians().sin_cos();
    let horizontal = -theta.sin();
    [horizontal * cos_a, theta.cos(), horizontal * sin_a]
}

fn colour(c: &Celestial, time: i64) -> [f32; 3] {
    c.gradient
        .as_ref()
        .and_then(|g| sample(g, time_of_day(time)))
        .unwrap_or(WHITE)
}

fn drawn(bodies: &[Body]) -> impl Iterator<Item = &Celestial> {
    bodies.iter().filter_map(|b| match b {
        Body::Drawn(c) => Some(c),
        Body::Vanilla | Body::Hidden => None,
    })
}

fn frame(dir: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let reference = if dir[1].abs() > 0.99 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let cross = [
        dir[1] * reference[2] - dir[2] * reference[1],
        dir[2] * reference[0] - dir[0] * reference[2],
        dir[0] * reference[1] - dir[1] * reference[0],
    ];
    let len = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    let right = cross.map(|v| v / len);
    let up = [
        right[1] * dir[2] - right[2] * dir[1],
        right[2] * dir[0] - right[0] * dir[2],
        right[0] * dir[1] - right[1] * dir[0],
    ];
    (right, up)
}

fn point(centre: [f32; 3], right: [f32; 3], up: [f32; 3], x: f32, y: f32) -> [f32; 3] {
    std::array::from_fn(|i| centre[i] + right[i] * x + up[i] * y)
}

fn billboard(dir: [f32; 3], half: f32, colour: [f32; 3], alpha: f32) -> Quad {
    let (right, up) = frame(dir);
    let centre = dir.map(|v| v * DISTANCE);
    Quad {
        corners: [
            point(centre, right, up, -half, -half),
            point(centre, right, up, -half, half),
            point(centre, right, up, half, half),
            point(centre, right, up, half, -half),
        ],
        colour,
        alpha,
    }
}

pub fn sun_quads(sky: &Sky, time: i64) -> Vec<Quad> {
    drawn(&sky.sun)
        .map(|c| {
            billboard(
                direction(progress(time, c), c.angle),
                SUN_HALF,
                colour(c, time),
                1.0,
            )
        })
        .collect()
}

pub fn moon_brightness(time: i64) -> f32 {
    let day = (time as f32 / DAY).floor().rem_euclid(MOON_PHASE_DAYS);
    let lit = (1.0 + (std::f32::consts::TAU * day / MOON_PHASE_DAYS).cos()) / 2.0;
    MOON_DARK_SIDE + (1.0 - MOON_DARK_SIDE) * lit
}

pub fn moon_quads(sky: &Sky, time: i64) -> Vec<Quad> {
    let lit = moon_brightness(time);
    drawn(&sky.moon)
        .map(|c| {
            billboard(
                direction(progress(time, c), c.angle),
                MOON_HALF,
                colour(c, time).map(|v| v * lit),
                1.0,
            )
        })
        .collect()
}

pub fn night_fade(time: i64) -> f32 {
    let t = time_of_day(time);
    (1.0 - (t - 18000.0).abs() / 6000.0).clamp(0.0, 1.0)
}

struct Lcg(u64);

impl Lcg {
    fn next_unit(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
}

fn star_list() -> &'static [([f32; 3], f32)] {
    STARS.get_or_init(|| {
        let mut rng = Lcg(STAR_SEED);
        (0..STAR_COUNT)
            .map(|_| {
                let z = rng.next_unit() * 2.0 - 1.0;
                let phi = rng.next_unit() * std::f32::consts::TAU;
                let ring = (1.0 - z * z).max(0.0).sqrt();
                let half = 0.2 + rng.next_unit() * 0.3;
                ([ring * phi.cos(), z, ring * phi.sin()], half)
            })
            .collect()
    })
}

pub fn star_quads(sky: &Sky, time: i64) -> Vec<Quad> {
    if drawn(&sky.stars).count() == 0 {
        return Vec::new();
    }
    let fade = night_fade(time);
    if fade <= 0.0 {
        return Vec::new();
    }
    star_list()
        .iter()
        .map(|&(dir, half)| billboard(dir, half, WHITE, fade))
        .collect()
}

fn arc_point(across: [f32; 3], t: f32, radius: f32) -> [f32; 3] {
    let (sin_t, cos_t) = t.sin_cos();
    [
        radius * cos_t * across[0],
        radius * sin_t,
        radius * cos_t * across[2],
    ]
}

pub fn rainbow_quads(sky: &Sky) -> Vec<Quad> {
    sky.rainbow
        .iter()
        .flat_map(|&angle| {
            let (sin_a, cos_a) = angle.to_radians().sin_cos();
            let across = [cos_a, 0.0, sin_a];
            (0..ARC_SEGMENTS).map(move |i| {
                let t0 = PI * i as f32 / ARC_SEGMENTS as f32;
                let t1 = PI * (i + 1) as f32 / ARC_SEGMENTS as f32;
                let inner = DISTANCE - ARC_THICKNESS;
                let outer = DISTANCE + ARC_THICKNESS;
                Quad {
                    corners: [
                        arc_point(across, t0, inner),
                        arc_point(across, t0, outer),
                        arc_point(across, t1, outer),
                        arc_point(across, t1, inner),
                    ],
                    colour: BANDS[i * BANDS.len() / ARC_SEGMENTS],
                    alpha: RAINBOW_ALPHA,
                }
            })
        })
        .collect()
}
