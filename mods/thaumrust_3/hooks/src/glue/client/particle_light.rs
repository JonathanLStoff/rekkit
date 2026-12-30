//! Glue for the light particles: the sparkle, the wisp and the arc of essentia.
//!
//! The makers are named by what the original's client proxy does with them. Each sends its particle four numbers:
//! the colour packed in one, the half size, the gravity, and one of the type's own.

use super::particles::{self, ARC, DARK_SPARKLE, DARK_WISP, SPARKLE, WISP};
use mod_api::*;
use std::sync::Arc;

/// The colour number whose particles cover what is behind them; the others glow.
pub const BLACK: i32 = 5;
pub const WHITE: i32 = 6;
/// A sparkle of no size of its own.
pub const SPARKLE_SIZE: f32 = 1.5;
/// How far wisps and arcs are seen, on fancy graphics; the engine has no fast ones.
const SIGHT: f64 = 50.0;
/// The ticks a sparkle shows each of its sprites.
const SPARKLE_FRAME_TICKS: i32 = 6;
const SPARKLE_FRAMES: i32 = 3;
const ARC_SIZE: f32 = 0.1;

/// `register_particle_providers`, for the types of this file.
pub fn providers(event: &mut RegisterParticleProvidersEvent<'_>) {
    for id in [SPARKLE, DARK_SPARKLE] {
        event.providers.register(id.into(), Arc::new(Sparkle));
    }
    for id in [WISP, DARK_WISP] {
        event.providers.register(id.into(), Arc::new(Wisp));
    }
    event.providers.register(ARC.into(), Arc::new(EssentiaArc));
}

// The makers.

/// `ClientProxy#sparkle`: four times in six on all particles, two on decreased, never on minimal.
pub fn sparkle(host: &mut dyn ClientHost, at: [f64; 3], size: f32, kind: i32, gravity: f32) {
    if particles::below(6) < particles::count_here(host, 2) {
        add_sparkle(host, at, size, kind, gravity, SPARKLE_FRAME_TICKS);
    }
}

/// `ClientProxy#blockSparkle`: sparkles all over the block at `pos`, by the setting. No `kind`, any of five.
pub fn block_sparkle(host: &mut dyn ClientHost, pos: [i32; 3], kind: Option<i32>, count: i32) {
    all_over(host, pos, kind, count, 0.2);
}

/// `UtilsFX#infusedStoneSparkle`: the same, but they fall half as fast.
pub fn infused_stone_sparkle(host: &mut dyn ClientHost, pos: [i32; 3], kind: i32, count: i32) {
    all_over(host, pos, Some(kind), count, 0.1);
}

fn all_over(host: &mut dyn ClientHost, pos: [i32; 3], kind: Option<i32>, count: i32, gravity: f32) {
    for _ in 0..particles::count_here(host, count) {
        let off: [f32; 3] = particles::draws();
        let at = std::array::from_fn(|i| f64::from(pos[i]) + f64::from(off[i]));
        let kind = kind.unwrap_or_else(|| particles::below(5));
        add_sparkle(host, at, 1.75, kind, gravity, 3 + particles::below(3));
    }
}

fn add_sparkle(
    host: &mut dyn ClientHost,
    at: [f64; 3],
    size: f32,
    kind: i32,
    gravity: f32,
    frame_ticks: i32,
) {
    let [scale, r, g, b] = particles::draws();
    let half = 0.1 * particles::base_scale(scale) * size;
    let id = if kind == BLACK { DARK_SPARKLE } else { SPARKLE };
    let data = [
        pack(sparkle_color(kind, [r, g, b])),
        half,
        gravity,
        frame_ticks as f32,
    ];
    particles::add(host, id, data, at, [0.0; 3]);
}

/// How a wisp's size goes: it grows and shrinks, or only shrinks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Swell {
    GrowsFirst,
    Shrinks,
}

/// `ClientProxy#wispFX`: a wisp of a colour that hangs in the air and sinks a little.
pub fn colored_wisp(host: &mut dyn ClientHost, at: [f64; 3], size: f32, rgb: [f32; 3]) {
    let look = (WISP, no_black_red(rgb));
    add_wisp(host, at, None, size, look, Swell::GrowsFirst, 0.02);
}

/// `ClientProxy#wispFX2`: one of a numbered colour, and `#wispFX3` with a place `to` drift towards.
pub fn wisp(
    host: &mut dyn ClientHost,
    at: [f64; 3],
    to: Option<[f64; 3]>,
    size: f32,
    kind: i32,
    swell: Swell,
    gravity: f32,
) {
    let id = if kind == BLACK { DARK_WISP } else { WISP };
    let look = (id, wisp_color(kind, particles::draws()));
    add_wisp(host, at, to, size, look, swell, gravity);
}

fn add_wisp(
    host: &mut dyn ClientHost,
    at: [f64; 3],
    to: Option<[f64; 3]>,
    size: f32,
    (id, rgb): (&str, [f32; 3]),
    swell: Swell,
    gravity: f32,
) {
    if !particles::in_sight(host, at, SIGHT) {
        return;
    }
    let [scale, life] = particles::draws();
    let life = lifetime(life);
    let velocity = to.map_or([0.0; 3], |to| {
        std::array::from_fn(|i| (to[i] - at[i]) / f64::from(life))
    });
    let half = 0.5 * particles::base_scale(scale) * size;
    let life = if swell == Swell::Shrinks { -life } else { life };
    let data = [pack(rgb), half, gravity, life as f32];
    particles::add(host, id, data, at, velocity);
}

/// `ClientProxy#sourceStreamFX`: a mote that arcs from a source over to its target, in the colour of its aspect.
pub fn essentia_arc(host: &mut dyn ClientHost, source: [f64; 3], target: [f64; 3], color: u32) {
    if !particles::in_sight(host, target, SIGHT) {
        return;
    }
    let [scale, life] = particles::draws();
    let rgb = [16, 8, 0].map(|shift| f32::from((color >> shift) as u8) / 255.0);
    let half = 0.5 * particles::base_scale(scale) * ARC_SIZE;
    let data = [pack(no_black_red(rgb)), half, 0.0, lifetime(life) as f32];
    let way = std::array::from_fn(|i| source[i] - target[i]);
    particles::add(host, ARC, data, source, way);
}

// Their numbers.

/// A wisp's or an arc's ticks, by a draw of 0 to 1: 36 to 51.
fn lifetime(draw: f32) -> i32 {
    (36.0 / (f64::from(draw) * 0.3 + 0.7)) as i32
}

/// The numbered colours the sparkle and the wisp share, by three draws of 0 to 1.
fn color(kind: i32, [r, g, b]: [f32; 3]) -> [f32; 3] {
    match kind {
        0 => [0.75 + r * 0.25, 0.25 + g * 0.25, 0.75 + b * 0.25],
        1 => [0.5 + r * 0.3, 0.5 + g * 0.3, 0.2],
        2 => [0.2, 0.2, 0.7 + b * 0.3],
        3 => [0.2, 0.7 + g * 0.3, 0.2],
        4 => [0.7 + r * 0.3, 0.2, 0.2],
        BLACK => [r * 0.1, g * 0.1, b * 0.1],
        WHITE => [0.8 + r * 0.2, 0.8 + g * 0.2, 0.8 + b * 0.2],
        _ => [1.0, 0.0, 0.0],
    }
}

/// Only the sparkle has the seventh.
fn sparkle_color(kind: i32, draws: [f32; 3]) -> [f32; 3] {
    let [_, g, b] = draws;
    match kind {
        7 => [0.2, 0.5 + g * 0.3, 0.6 + b * 0.3],
        _ => color(kind, draws),
    }
}

fn wisp_color(kind: i32, draws: [f32; 3]) -> [f32; 3] {
    color(kind, draws)
}

/// The original takes a red of 0 for "none given" and makes it 1.
pub fn no_black_red([r, g, b]: [f32; 3]) -> [f32; 3] {
    [if r == 0.0 { 1.0 } else { r }, g, b]
}

/// A colour of 24 bits in one number, which an `f32` holds exactly.
pub fn pack(rgb: [f32; 3]) -> f32 {
    let [r, g, b] = rgb.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u32);
    (r << 16 | g << 8 | b) as f32
}

pub fn unpack(packed: f64) -> [f32; 3] {
    let packed = packed as u32;
    [16, 8, 0].map(|shift| f32::from((packed >> shift) as u8) / 255.0)
}

// Their motion. In the first tick `state` is what the maker sent: colour, half size, gravity, the type's own.

fn tint(particle: &mut ModParticle, alpha: f32) {
    let [r, g, b] = unpack(particle.state[0]);
    particle.rgba = [r, g, b, alpha];
}

fn fall(particle: &mut ModParticle, gravity: f64, drag: f64) {
    particle.velocity[1] -= 0.04 * gravity;
    for (at, v) in particle.position.iter_mut().zip(&mut particle.velocity) {
        *at += *v;
        *v *= drag;
    }
}

/// How big a wisp or an arc that grows first is, of its full size.
fn swelling(age: i32, lifetime: i32) -> f32 {
    let of_half = age as f32 / (lifetime / 2) as f32;
    let left = if of_half > 1.0 {
        2.0 - of_half
    } else {
        of_half
    };
    left.max(0.0)
}

/// Shrinks from the start and passes through its four sprites. Its own number: the ticks of each sprite.
struct Sparkle;
impl ParticleProvider for Sparkle {
    fn tick(&self, particle: &mut ModParticle) {
        let [_, half, gravity, frame_ticks] = particle.state;
        let frame_ticks = (frame_ticks as i32).max(1);
        if particle.age == 1 {
            tint(particle, 1.0);
            particle.lifetime = SPARKLE_FRAMES * frame_ticks;
        }
        fall(particle, gravity, 0.908);
        particle.frame = (particle.age / frame_ticks) as u32;
        let left = (particle.lifetime - particle.age + 1) as f32 / particle.lifetime as f32;
        particle.size = half as f32 * left;
    }
}

/// Its own number: its ticks, negative if it only shrinks.
struct Wisp;
impl ParticleProvider for Wisp {
    fn tick(&self, particle: &mut ModParticle) {
        let [_, half, gravity, life] = particle.state;
        if particle.age == 1 {
            tint(particle, 0.5);
            particle.lifetime = life.abs() as i32;
        }
        fall(particle, gravity, 0.98);
        let (age, lifetime) = (particle.age, particle.lifetime);
        let scale = if life < 0.0 {
            (lifetime - age) as f32 / lifetime as f32
        } else {
            swelling(age, lifetime)
        };
        particle.size = half as f32 * scale;
    }
}

/// Goes from where it is made along the velocity it was given, backwards, and a block higher on the way.
/// Its own number: its ticks. After the first tick `state` is the place it goes to and the half size.
struct EssentiaArc;
impl ParticleProvider for EssentiaArc {
    fn tick(&self, particle: &mut ModParticle) {
        if particle.age == 1 {
            tint(particle, 0.5);
            let [_, half, _, life] = particle.state;
            particle.lifetime = life as i32;
            let [x, y, z] = std::array::from_fn(|i| particle.position[i] - particle.velocity[i]);
            particle.state = [x, y, z, half];
        }
        let lifetime = f64::from(particle.lifetime);
        let age = f64::from(particle.age - 1);
        let left = 1.0 - age / lifetime;
        let from_middle = 1.0 - age / (lifetime / 2.0);
        for i in 0..3 {
            particle.position[i] = particle.state[i] + particle.velocity[i] * left;
        }
        particle.position[1] += 1.0 - from_middle * from_middle;
        particle.size = particle.state[3] as f32 * swelling(particle.age, particle.lifetime);
    }
}

#[cfg(test)]
mod tests {
    use super::super::particles::tests::{spawned, step};
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn a_colour_survives_the_way_to_its_particle() {
        for rgb in [[1.0, 1.0, 1.0], [0.0, 0.2, 0.0], [0.8, 0.0, 1.0]] {
            assert_eq!(unpack(f64::from(pack(rgb))), rgb);
        }
    }

    #[test]
    fn numbered_colours_are_the_originals() {
        assert_eq!(color(4, [0.0; 3]), [0.7, 0.2, 0.2]);
        assert_eq!(color(BLACK, [1.0; 3]), [0.1; 3]);
        assert_eq!(color(WHITE, [0.0; 3]), [0.8; 3]);
        assert_eq!(sparkle_color(7, [0.0; 3]), [0.2, 0.5, 0.6]);
        assert_eq!(wisp_color(7, [0.0; 3]), [1.0, 0.0, 0.0]);
        assert_eq!(no_black_red([0.0, 0.5, 0.5]), [1.0, 0.5, 0.5]);
    }

    #[test]
    fn a_wisp_lives_36_to_51_ticks() {
        assert_eq!([lifetime(1.0), lifetime(0.0)], [36, 51]);
    }

    #[test]
    fn a_sparkle_shrinks_through_its_sprites_for_18_ticks() {
        let mut sparkle = spawned([0.0; 3], [0.0; 3], [pack([0.2; 3]), 0.18, 0.0, 6.0]);
        let mut seen = Vec::new();
        while step(&Sparkle, &mut sparkle) {
            seen.push((sparkle.frame, sparkle.size));
        }
        assert_eq!(seen.len(), 18);
        assert_eq!([seen[0].0, seen[5].0, seen[11].0, seen[17].0], [0, 1, 2, 3]);
        assert!(near(seen[0].1.into(), 0.18) && near(seen[17].1.into(), 0.01));
        assert!(seen.windows(2).all(|pair| pair[1].1 < pair[0].1));
        assert_eq!(sparkle.position, [0.0; 3]);
        assert_eq!(sparkle.rgba[3], 1.0);
    }

    #[test]
    fn gravity_pulls_a_sparkle_and_lifts_a_wisp_when_negative() {
        let mut sparkle = spawned([0.0; 3], [0.0; 3], [0.0, 0.1, 0.2, 3.0]);
        assert!(step(&Sparkle, &mut sparkle));
        assert!(near(sparkle.position[1], -0.008));
        let mut wisp = spawned([0.0; 3], [0.0; 3], [0.0, 0.1, -0.025, -36.0]);
        while step(&Wisp, &mut wisp) {}
        assert!(wisp.position[1] > 0.4, "{:?}", wisp.position);
    }

    #[test]
    fn a_wisp_grows_first_or_only_shrinks() {
        let sizes = |life: f32| {
            let mut wisp = spawned([0.0; 3], [0.0; 3], [0.0, 1.0, 0.0, life]);
            let mut sizes = Vec::new();
            while step(&Wisp, &mut wisp) {
                sizes.push(wisp.size);
            }
            sizes
        };
        let (grows, shrinks) = (sizes(40.0), sizes(-40.0));
        assert_eq!((grows.len(), shrinks.len()), (40, 40));
        assert_eq!((grows[0], grows[19], grows[39]), (0.05, 1.0, 0.0));
        assert_eq!((shrinks[0], shrinks[19], shrinks[39]), (0.975, 0.5, 0.0));
        assert!(sizes(37.0).iter().all(|size| *size >= 0.0));
    }

    #[test]
    fn an_arc_leaves_its_source_rises_a_block_and_ends_at_its_target() {
        let (source, target) = ([4.0, 1.0, 0.0], [0.0, 1.0, 2.0]);
        let way = std::array::from_fn(|i| source[i] - target[i]);
        let mut arc = spawned(source, way, [0.0, 0.1, 0.0, 40.0]);
        let mut path = Vec::new();
        while step(&EssentiaArc, &mut arc) {
            path.push(arc.position);
        }
        assert_eq!(path.len(), 40);
        assert!((0..3).all(|i| near(path[0][i], source[i])));
        let middle = [2.0, 2.0, 1.0];
        assert!((0..3).all(|i| near(path[20][i], middle[i])));
        assert!((0..3).all(|i| (path[39][i] - target[i]).abs() < 0.11));
    }
}
