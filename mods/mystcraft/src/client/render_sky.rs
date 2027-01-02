use crate::age::spec::{Body, Celestial, Sky};
use crate::world::sky::{sample, sky_colour, time_of_day, DAY};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

const DISTANCE: f32 = 100.0;
const SUN_HALF: f32 = 30.0;
const MOON_HALF: f32 = 20.0;
const MOON_PHASES: f32 = 8.0;
const MOON_DARK_SIDE: f32 = 0.15;
const DISC_SEGMENTS: usize = 24;
const STAR_CANDIDATES: usize = 1500;
const STAR_MIN_SQ: f32 = 0.01;
const STAR_MAX_SQ: f32 = 1.0;
const STAR_SEED: u64 = 0x5EED_0F5C_A1E5;
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const STRIPS: usize = 50;
const STRIP_WIDTH: f32 = 1.0;
const ARC_RADIUS: f32 = 100.0;
const ARC_SEGMENTS: usize = 10;
const MOON_BAND_ALPHA: f32 = 0.3;
const ARC_HUE: f32 = 240.0;
const ARC_VALUE: f32 = 200.0 / 255.0;
const RAINBOW_ALPHA: f32 = 0.5;

static STARS: OnceLock<Vec<([f32; 3], f32)>> = OnceLock::new();

#[derive(Debug, Clone, PartialEq)]
pub struct Quad {
    pub corners: [[f32; 3]; 4],
    pub colour: [f32; 3],
    pub alpha: f32,
}

pub fn progress(time: i64, c: &Celestial) -> f32 {
    if c.wavelength <= 0.0 {
        return c.phase.rem_euclid(1.0);
    }
    let period = DAY * c.wavelength;
    ((time as f32).rem_euclid(period) / period + c.phase).rem_euclid(1.0)
}

pub fn direction(progress: f32, angle_deg: f32) -> [f32; 3] {
    let theta = (progress - 0.25) * TAU;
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

fn fan(dir: [f32; 3], half: f32, rim: &[(f32, f32)], colour: [f32; 3], alpha: f32) -> Vec<Quad> {
    let (right, up) = frame(dir);
    let centre = dir.map(|v| v * DISTANCE);
    let edge: Vec<[f32; 3]> = rim
        .iter()
        .map(|&(x, y)| point(centre, right, up, half * x, half * y))
        .collect();
    (0..edge.len())
        .map(|i| {
            let next = edge[(i + 1) % edge.len()];
            Quad {
                corners: [centre, edge[i], next, next],
                colour,
                alpha,
            }
        })
        .collect()
}

fn full_rim() -> Vec<(f32, f32)> {
    (0..DISC_SEGMENTS)
        .map(|i| {
            let a = TAU * i as f32 / DISC_SEGMENTS as f32;
            (a.cos(), a.sin())
        })
        .collect()
}

fn lit_rim(k: f32) -> Vec<(f32, f32)> {
    let half = DISC_SEGMENTS / 2;
    let mut rim: Vec<(f32, f32)> = (0..=half)
        .map(|j| {
            let a = PI / 2.0 - PI * j as f32 / half as f32;
            (a.cos(), a.sin())
        })
        .collect();
    for j in 1..half {
        let b = -PI / 2.0 + PI * j as f32 / half as f32;
        rim.push((-k * b.cos(), b.sin()));
    }
    rim
}

pub fn sun_quads(sky: &Sky, time: i64) -> Vec<Quad> {
    drawn(&sky.sun)
        .flat_map(|c| {
            fan(
                direction(progress(time, c), c.angle),
                SUN_HALF,
                &full_rim(),
                colour(c, time),
                1.0,
            )
        })
        .collect()
}

pub fn moon_phase(time: i64, c: &Celestial) -> f32 {
    let index = if c.wavelength <= 0.0 {
        0.0
    } else {
        ((time as f32) / (DAY * c.wavelength))
            .floor()
            .rem_euclid(MOON_PHASES)
    };
    (TAU * index / MOON_PHASES).cos()
}

pub fn moon_quads(sky: &Sky, time: i64) -> Vec<Quad> {
    drawn(&sky.moon)
        .flat_map(|c| {
            let dir = direction(progress(time, c), c.angle);
            let tint = colour(c, time);
            let mut quads = Vec::new();
            if c.gradient.is_some() {
                quads.extend(fan(dir, MOON_HALF, &full_rim(), tint, MOON_BAND_ALPHA));
            }
            quads.extend(fan(
                dir,
                MOON_HALF,
                &full_rim(),
                tint.map(|v| v * MOON_DARK_SIDE),
                1.0,
            ));
            quads.extend(fan(
                dir,
                MOON_HALF,
                &lit_rim(moon_phase(time, c)),
                tint,
                1.0,
            ));
            quads
        })
        .collect()
}

pub fn cube_quads(colour: [f32; 3]) -> Vec<Quad> {
    let mut quads = Vec::with_capacity(6);
    for axis in 0..3 {
        for sign in [1.0_f32, -1.0] {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let corner = |a: f32, b: f32| {
                let mut p = [0.0_f32; 3];
                p[axis] = sign * DISTANCE;
                p[u] = a * DISTANCE;
                p[v] = b * DISTANCE;
                p
            };
            quads.push(Quad {
                corners: [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                colour,
                alpha: 1.0,
            });
        }
    }
    quads
}

pub fn background_quads(sky: &Sky, time: i64) -> Vec<Quad> {
    let t = time_of_day(time);
    let colour = match &sky.end_background {
        Some(gradient) => sample(gradient, t),
        None => sky_colour(sky, t),
    };
    colour.map_or_else(Vec::new, cube_quads)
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
        let mut stars = Vec::new();
        for _ in 0..STAR_CANDIDATES {
            let p = [0, 1, 2].map(|_| rng.next_unit() * 2.0 - 1.0);
            let sq = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            if (STAR_MIN_SQ..=STAR_MAX_SQ).contains(&sq) {
                let len = sq.sqrt();
                let half = 0.15 + 0.1 * rng.next_unit();
                stars.push((p.map(|v| v / len), half));
            }
        }
        stars
    })
}

pub fn star_quads(sky: &Sky, time: i64) -> Vec<Quad> {
    let Some(c) = drawn(&sky.stars).next() else {
        return Vec::new();
    };
    let fade = night_fade(time);
    if fade <= 0.0 {
        return Vec::new();
    }
    let tint = colour(c, time);
    let (sin_a, cos_a) = c.angle.to_radians().sin_cos();
    let pole = [-sin_a, 0.0, cos_a];
    let spin = TAU * progress(time, c);
    star_list()
        .iter()
        .map(|&(dir, half)| billboard(spin_about(dir, pole, spin), half, tint, fade))
        .collect()
}

fn spin_about(v: [f32; 3], axis: [f32; 3], angle: f32) -> [f32; 3] {
    let (sin, cos) = angle.sin_cos();
    let cross = [
        axis[1] * v[2] - axis[2] * v[1],
        axis[2] * v[0] - axis[0] * v[2],
        axis[0] * v[1] - axis[1] * v[0],
    ];
    let dot = axis[0] * v[0] + axis[1] * v[1] + axis[2] * v[2];
    std::array::from_fn(|i| v[i] * cos + cross[i] * sin + axis[i] * dot * (1.0 - cos))
}

fn hsv_to_rgb(hue: f32) -> [f32; 3] {
    let v = ARC_VALUE;
    let h = hue / 60.0;
    let x = v * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    match h.floor() as u32 {
        0 => [v, x, 0.0],
        1 => [x, v, 0.0],
        2 => [0.0, v, x],
        _ => [0.0, x, v],
    }
}

fn arc_point(across: [f32; 3], along: [f32; 3], lat: f32, theta: f32, side: f32) -> [f32; 3] {
    let z = -ARC_RADIUS * theta.cos();
    let h = side * ARC_RADIUS * theta.sin();
    let mut p: [f32; 3] = std::array::from_fn(|i| across[i] * lat + along[i] * z);
    p[1] += h;
    p
}

pub fn rainbow_quads(sky: &Sky) -> Vec<Quad> {
    let mut quads = Vec::with_capacity(sky.rainbow.len() * 2 * STRIPS * ARC_SEGMENTS);
    for &angle in &sky.rainbow {
        let (sin_a, cos_a) = angle.to_radians().sin_cos();
        let across = [cos_a, 0.0, sin_a];
        let along = [-sin_a, 0.0, cos_a];
        for side in [1.0_f32, -1.0] {
            for k in 0..STRIPS {
                let lat0 = (k as f32 - STRIPS as f32 / 2.0) * STRIP_WIDTH;
                let lat1 = lat0 + STRIP_WIDTH;
                let colour = hsv_to_rgb(k as f32 / STRIPS as f32 * ARC_HUE);
                for i in 0..ARC_SEGMENTS {
                    let ta = PI * i as f32 / ARC_SEGMENTS as f32;
                    let tb = PI * (i + 1) as f32 / ARC_SEGMENTS as f32;
                    quads.push(Quad {
                        corners: [
                            arc_point(across, along, lat0, ta, side),
                            arc_point(across, along, lat1, ta, side),
                            arc_point(across, along, lat1, tb, side),
                            arc_point(across, along, lat0, tb, side),
                        ],
                        colour,
                        alpha: RAINBOW_ALPHA,
                    });
                }
            }
        }
    }
    quads
}
