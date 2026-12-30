//! Glue for the block particles: the bubble, the burst, the spiral of smoke, the lava spark and the runes.
//!
//! The makers are named by what the original's client proxy does with them. All but the last are particles of the
//! engine. A rune does not turn to the player but stands before a side of its block, which no particle can: the
//! runes are kept here, moved by `client_tick` and drawn by `draw` with a pipeline of their own.

use super::particle_light::{pack, unpack};
use super::particles::{self, BUBBLE, BURST, LAVA_SPARK, SMOKE_SPIRAL};
use mod_api::*;
use std::f32::consts::PI;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tc::bellows::Facing;
use tc::infernal_furnace::spark;

/// How far bubbles are seen, on fancy graphics; the engine has no fast ones.
const SIGHT: f64 = 50.0;
/// The bubble's, the smoke's and, over the fade, the rune's.
const ALPHA: f32 = 0.66;
/// How fast a bubble rises more each tick, if its maker does not say.
const BUBBLE_SPEED: f32 = 0.002;
const FROTH_COLOR: [f32; 3] = [0.5, 0.5, 0.7];
const WHITE: [f32; 3] = [1.0; 3];
const BURST_TICKS: i32 = 31;
/// Half the height of a spark's box, by which it lies on the ground.
const SPARK_HALF: f64 = 0.1;

/// `register_particle_providers`, for the types of this file.
pub fn providers(event: &mut RegisterParticleProvidersEvent<'_>) {
    event.providers.register(BUBBLE.into(), Arc::new(Bubble));
    event.providers.register(BURST.into(), Arc::new(Burst));
    event
        .providers
        .register(SMOKE_SPIRAL.into(), Arc::new(SmokeSpiral));
    event
        .providers
        .register(LAVA_SPARK.into(), Arc::new(LavaSpark));
}

// The makers.

/// `ClientProxy#crucibleBoil`: bubbles on a boiling crucible, `fluid_height` above its floor, each in the
/// colour of one of the aspects in it. `strength` is how hard it boils.
pub fn crucible_boil(
    host: &mut dyn ClientHost,
    pos: [i32; 3],
    fluid_height: f32,
    aspects: &[u32],
    strength: i32,
) {
    for _ in 0..particles::count_here(host, 1) {
        let [x, z] = particles::draws();
        let at = over(pos, [x, 0.1 + fluid_height, z]);
        let rgb = match i32::try_from(aspects.len()) {
            Ok(many) if many > 0 => rgb(aspects[particles::below(many) as usize]),
            _ => WHITE,
        };
        bubble(host, at, rgb, 3, 0.003 * strength as f32);
    }
}

/// `ClientProxy#alembicSpill`: bubbles on the rim of an alembic that holds something of this colour.
pub fn alembic_spill(host: &mut dyn ClientHost, pos: [i32; 3], aspect: u32) {
    for _ in 0..particles::count_here(host, 2) {
        let [x, y, z] = particles::draws();
        bubble(host, over(pos, [x, 0.8 + y * 0.1, z]), rgb(aspect), 3, 0.01);
    }
}

/// `ClientProxy#crucibleBubble`.
pub fn crucible_bubble(host: &mut dyn ClientHost, at: [f64; 3], rgb: [f32; 3]) {
    bubble(host, at, rgb, 1, BUBBLE_SPEED);
}

/// `ClientProxy#crucibleFroth`: a bubble that stays on the fluid and bursts soon.
pub fn crucible_froth(host: &mut dyn ClientHost, at: [f64; 3]) {
    froth(host, at, 4 + particles::below(3), 0.0);
}

/// `ClientProxy#crucibleFrothDown`: one that runs down the side.
pub fn crucible_froth_down(host: &mut dyn ClientHost, at: [f64; 3]) {
    froth(host, at, 12 + particles::below(12), -0.005);
}

/// `ClientProxy#burst`: the flash of something that ends.
pub fn burst(host: &mut dyn ClientHost, at: [f64; 3], size: f32) {
    let [scale] = particles::draws();
    let data = [particles::base_scale(scale) * size, 0.0, 0.0, 0.0];
    particles::add(host, BURST, data, at, [0.0; 3]);
}

/// `ClientProxy#smokeSpiral`: a puff that winds down a ball of `radius` around `center`, from `start` degrees,
/// but never below the height `floor`.
pub fn smoke_spiral(
    host: &mut dyn ClientHost,
    center: [f64; 3],
    radius: f32,
    start: i32,
    floor: i32,
) {
    let [scale] = particles::draws();
    let half = 0.15 * particles::base_scale(scale);
    let data = [radius, start as f32, floor as f32, half];
    particles::add(host, SMOKE_SPIRAL, data, center, [0.0; 3]);
}

/// `ClientProxy#furnaceLavaFx`: a spark out of the front of the infernal furnace with its heart at `pos`. The
/// provider sees no blocks, so it is told where the ground before the furnace is.
pub fn furnace_lava(host: &mut dyn ClientHost, pos: [i32; 3], front: Facing) {
    let (at, velocity) = spark(pos, front, particles::draws());
    let [scale, size, life] = particles::draws();
    let half = 0.1 * particles::base_scale(scale) * (size * 2.0 + 0.2);
    let life = (16.0 / (f64::from(life) * 0.8 + 0.2)) as i32;
    let [x, y, z] = pos;
    let [dx, _, dz] = front.step();
    let below = [x + dx * 2, y - 1, z + dz * 2];
    let level = host.client_session().client_level();
    let solid = level
        .and_then(|level| level.block_face_sturdy(&*host, below, BlockFace::Up, SupportType::Full));
    let ground = if solid == Some(true) {
        y as f32
    } else {
        f32::MIN
    };
    let data = [half, life as f32, ground, 0.0];
    particles::add(host, LAVA_SPARK, data, at, velocity);
}

/// `ClientProxy#blockRunes`: a rune before one side of the block at `pos`, for three times `duration` ticks.
pub fn block_runes(host: &dyn ClientHost, pos: [i32; 3], rgb: [f32; 3], duration: i32) {
    let [x, y] = particles::draws();
    let rune = Rune {
        center: pos.map(|v| f64::from(v) + 0.5),
        rgb: super::particle_light::no_black_red(rgb),
        side: particles::below(4),
        sprite: particles::below(16),
        offset: [f64::from(x) * 0.2, f64::from(y) * 0.6 - 0.3],
        half: 0.15 * (1.0 + particles::gaussian() * 0.1),
        age: 0,
        lifetime: 3 * duration,
        fallen: [0.0; 2],
        speed: 0.0,
        alpha: 0.0,
    };
    let mut runes = runes();
    runes.enter(host.dimension());
    if runes.lit.len() < MOST_RUNES {
        runes.lit.push(rune);
    }
}

/// A place over the block at `pos`, by draws for x and z that keep it off the rim.
fn over(pos: [i32; 3], [x, y, z]: [f32; 3]) -> [f64; 3] {
    let off = [0.2 + x * 0.6, y, 0.2 + z * 0.6];
    std::array::from_fn(|i| f64::from(pos[i]) + f64::from(off[i]))
}

fn rgb(color: u32) -> [f32; 3] {
    unpack(f64::from(color & 0xFF_FFFF))
}

fn bubble(host: &mut dyn ClientHost, at: [f64; 3], rgb: [f32; 3], age: i32, speed: f32) {
    if !particles::in_sight(host, at, SIGHT) {
        return;
    }
    let [life] = particles::draws();
    add_bubble(host, at, rgb, 1.0, bubble_ticks(age, life), speed, [1.0; 3]);
}

fn froth(host: &mut dyn ClientHost, at: [f64; 3], ticks: i32, speed: f32) {
    add_bubble(host, at, FROTH_COLOR, 0.75, ticks, speed, [0.2, 0.1, 0.2]);
}

fn add_bubble(
    host: &mut dyn ClientHost,
    at: [f64; 3],
    rgb: [f32; 3],
    size: f32,
    ticks: i32,
    speed: f32,
    haste: [f32; 3],
) {
    let [scale, small, x, y, z] = particles::draws();
    let half = 0.1 * particles::base_scale(scale) * (small * 0.3 + 0.2) * size;
    let velocity = [(x * 2.0 - 1.0) * 0.02, y * 0.02, (z * 2.0 - 1.0) * 0.02];
    let velocity = std::array::from_fn(|i| f64::from(velocity[i] * haste[i]));
    let data = [pack(rgb), half, speed, ticks as f32];
    particles::add(host, BUBBLE, data, at, velocity);
}

/// A bubble's ticks, by the age its maker gives it and a draw of 0 to 1: 10 to 42 more than that.
fn bubble_ticks(age: i32, draw: f32) -> i32 {
    (f64::from(age + 2) + 8.0 / (f64::from(draw) * 0.8 + 0.2)) as i32
}

// Their motion. In the first tick `state` is what the maker sent.

/// `state`: colour, half size, what it rises more each tick, its ticks. Pops in its last three.
struct Bubble;
impl ParticleProvider for Bubble {
    fn tick(&self, particle: &mut ModParticle) {
        let [color, half, speed, ticks] = particle.state;
        if particle.age == 1 {
            let [r, g, b] = unpack(color);
            particle.rgba = [r, g, b, ALPHA];
            particle.size = half as f32;
            particle.lifetime = ticks as i32;
        }
        particle.velocity[1] += speed;
        if speed > 0.0 {
            let [a, b, c, d] = particles::draws().map(f64::from);
            particle.velocity[0] += (a - b) * 0.01;
            particle.velocity[2] += (c - d) * 0.01;
        }
        for (at, v) in particle.position.iter_mut().zip(&mut particle.velocity) {
            *at += *v;
            *v *= 0.85;
        }
        let left = particle.lifetime - particle.age;
        particle.frame = (3 - left).clamp(0, 3) as u32;
    }
}

/// `state`: half size, its ticks, the height of the ground. Vanilla's lava spark, but with the speed it was given
/// and without its smoke, which a provider cannot make.
struct LavaSpark;
impl ParticleProvider for LavaSpark {
    fn tick(&self, particle: &mut ModParticle) {
        let [half, ticks, ground, _] = particle.state;
        if particle.age == 1 {
            particle.lifetime = ticks as i32;
        }
        particle.velocity[1] -= 0.03;
        for (at, v) in particle.position.iter_mut().zip(&mut particle.velocity) {
            *at += *v;
            *v *= 0.999;
        }
        if particle.position[1] < ground + SPARK_HALF {
            particle.position[1] = ground + SPARK_HALF;
            let [x, _, z] = particle.velocity;
            particle.velocity = [x * 0.7, 0.0, z * 0.7];
        }
        let gone = particle.age as f32 / particle.lifetime as f32;
        particle.size = half as f32 * (1.0 - gone * gone);
    }
}

/// `state`: half size. Stands still and shows one sprite a tick.
struct Burst;
impl ParticleProvider for Burst {
    fn tick(&self, particle: &mut ModParticle) {
        particle.lifetime = BURST_TICKS;
        particle.size = particle.state[0] as f32;
        particle.frame = particle.age as u32 % 32;
    }
}

/// `state`: radius, start in degrees, lowest height, half size. Its velocity is not one: it keeps the centre.
struct SmokeSpiral;
impl ParticleProvider for SmokeSpiral {
    fn tick(&self, particle: &mut ModParticle) {
        let first = particle.age == 1;
        if first {
            particle.velocity = particle.position;
            particle.lifetime = 20 + particles::below(10);
            particle.size = particle.state[3] as f32;
            particle.rgba = [1.0, 1.0, 1.0, ALPHA];
        }
        let [radius, start, floor, _] = particle.state;
        let (center, lifetime) = (particle.velocity, particle.lifetime);
        let at = |age: i32| {
            let way = age as f32 / lifetime as f32;
            let off = spiral(start as f32, way).map(|v| f64::from(v) * radius);
            let [x, y, z] = std::array::from_fn(|i| center[i] + off[i]);
            [x, y.max(floor + 0.1), z]
        };
        // The original draws it at its age and the part of the tick gone by, so a tick ahead of others.
        if first {
            particle.previous = at(1);
        }
        particle.position = at(particle.age + 1);
        particle.frame = particle.age as u32 % 4;
    }
}

/// Where on a ball of radius 1 the smoke is, `way` of 0 to 1 along: twice around, from the top to the bottom.
fn spiral(start: f32, way: f32) -> [f32; 3] {
    let around = (start + 720.0 * way) / 180.0 * PI;
    let up = (90.0 - 180.0 * way) / 180.0 * PI;
    [-around.sin() * up.cos(), up.sin(), around.cos() * up.cos()]
}

// The runes.

const PIPELINE: &str = "thaumrust_3:runes";
/// The sixteen runes in rows of four.
const SHEET: &str = "thaumrust_3:block/runes";
/// A quarter of the quads all mods share in a view.
const MOST_RUNES: usize = 1024;

struct Rune {
    /// The middle of its block.
    center: [f64; 3],
    rgb: [f32; 3],
    /// Quarter turns around the block.
    side: i32,
    sprite: i32,
    /// Off the middle of its side: up, and to the side.
    offset: [f64; 2],
    half: f64,
    age: i32,
    lifetime: i32,
    /// How far it has sunk, a tick ago and now.
    fallen: [f64; 2],
    speed: f64,
    alpha: f32,
}

impl Rune {
    /// False once it is over. Lights up in a fifth of its time and goes out over the rest.
    fn tick(&mut self) -> bool {
        let rise = self.lifetime as f32 / 5.0;
        self.alpha = if self.age as f32 <= rise {
            self.age as f32 / rise.max(f32::MIN_POSITIVE)
        } else {
            (self.lifetime - self.age) as f32 / self.lifetime as f32
        };
        let lives = self.age < self.lifetime;
        self.age += 1;
        self.speed += 0.04 * 0.03;
        self.fallen = [self.fallen[1], self.fallen[1] + self.speed];
        lives
    }

    /// Its corners in the world: top left, bottom left, bottom right, top right from outside the block.
    fn corners(&self, partial: f32) -> [[f64; 3]; 4] {
        let [before, now] = self.fallen;
        let fallen = before + (now - before) * f64::from(partial);
        let (sin, cos) = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][self.side as usize % 4];
        [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].map(|[up, aside]| {
            let up = self.offset[0] + up * self.half;
            // To the left, seen from the north, is east.
            let (x, z) = (aside * self.half - self.offset[1], -0.51);
            [
                self.center[0] + x * cos + z * sin,
                self.center[1] + up - fallen,
                self.center[2] - x * sin + z * cos,
            ]
        })
    }

    /// The sheet's part for each corner.
    fn uv(&self) -> [[f32; 2]; 4] {
        let [u, v] = [self.sprite % 4, self.sprite / 4].map(|cell| cell as f32 / 4.0);
        // As much of a cell as the original takes of its own.
        let (u1, v1) = (u + 0.999 / 4.0, v + 0.999 / 4.0);
        [[u, v], [u, v1], [u1, v1], [u1, v]]
    }

    fn color(&self) -> u32 {
        let [r, g, b] = self.rgb;
        [self.alpha / 2.0, r, g, b]
            .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u32)
            .into_iter()
            .fold(0, |all, c| all << 8 | c)
    }
}

struct Runes {
    dimension: String,
    lit: Vec<Rune>,
    pipeline: Option<RenderPipelineRef>,
}

impl Runes {
    /// The runes of another dimension are gone.
    fn enter(&mut self, dimension: &str) {
        if self.dimension != dimension {
            self.dimension = dimension.into();
            self.lit.clear();
        }
    }
}

fn runes() -> MutexGuard<'static, Runes> {
    static RUNES: Mutex<Runes> = Mutex::new(Runes {
        dimension: String::new(),
        lit: Vec::new(),
        pipeline: None,
    });
    RUNES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `client_tick_post`. Nothing moves while the game is paused.
pub fn client_tick(host: &dyn ClientHost) {
    let mut runes = runes();
    if host.local_player().is_none() {
        runes.lit.clear();
    }
    if runes.lit.is_empty() || host.is_paused() {
        return;
    }
    runes.enter(host.dimension());
    runes.lit.retain_mut(Rune::tick);
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    let (Ok(id), Ok(sheet)) = (Identifier::parse(PIPELINE), Identifier::parse(SHEET)) else {
        return;
    };
    let pipeline = RenderPipeline::new(id.clone(), id, PipelineBlend::Additive, WorldDepth::Tested);
    let pipeline = pipeline.textured(PipelineTexture::Sprite(sheet));
    event.pipelines.push(pipeline.optional());
}

/// `client_setup` and `client_resources_reloaded`: a reload makes the pipeline anew.
pub fn resources_loaded(host: &dyn ClientHost) {
    let found = Identifier::parse(PIPELINE)
        .ok()
        .and_then(|id| host.render_assets().render_pipeline(&id).ok());
    if found.is_none() {
        log::error!("no pipeline {PIPELINE}: runes are not drawn");
    }
    runes().pipeline = found;
}

/// `submit_custom_geometry`.
pub fn draw(event: &mut SubmitCustomGeometryEvent<'_>) {
    let runes = runes();
    let Some(pipeline) = runes.pipeline.filter(|_| !runes.lit.is_empty()) else {
        return;
    };
    let partial = event.view.partial_tick;
    let quads: Vec<PipelineQuad> = runes
        .lit
        .iter()
        .map(|rune| {
            let mut quad = PipelineQuad::spanning(rune.corners(partial), rune.color());
            quad.uv = rune.uv();
            quad
        })
        .collect();
    // Refused only when other mods have used up the view's quads: the runes miss a frame.
    if let Err(error) = event.draw.pipeline_quads(pipeline, &quads) {
        log::debug!("the runes are not drawn: {error:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::super::particles::tests::{spawned, step};
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-4
    }

    fn rune(side: i32) -> Rune {
        Rune {
            center: [0.5; 3],
            rgb: [1.0, 0.0, 0.5],
            side,
            sprite: 6,
            offset: [0.1, 0.3],
            half: 0.15,
            age: 0,
            lifetime: 30,
            fallen: [0.0; 2],
            speed: 0.0,
            alpha: 0.0,
        }
    }

    #[test]
    fn a_lava_spark_flies_out_falls_and_lies_on_the_ground() {
        let mut spark = spawned([0.0, 64.3, 0.0], [0.15, 0.1, 0.0], [0.2, 40.0, 64.0, 0.0]);
        let mut seen = Vec::new();
        while step(&LavaSpark, &mut spark) {
            seen.push((spark.position, spark.size));
        }
        assert_eq!(seen.len(), 40);
        assert!(seen[1].0[1] > 64.3 && seen[1].0[0] > 0.29);
        assert!(seen.iter().all(|(at, _)| at[1] >= 64.1));
        assert_eq!(seen[39].0[1], 64.1);
        assert!(seen[39].0[0] < 3.0);
        assert!(seen.windows(2).all(|pair| pair[1].1 < pair[0].1));
        assert_eq!(seen[39].1, 0.0);
    }

    #[test]
    fn a_bubble_lives_by_its_makers_age() {
        assert_eq!([bubble_ticks(1, 1.0), bubble_ticks(1, 0.0)], [11, 43]);
        assert_eq!([bubble_ticks(3, 1.0), bubble_ticks(3, 0.0)], [13, 45]);
    }

    #[test]
    fn a_bubble_rises_and_pops_in_its_last_three_ticks() {
        let data = [pack([0.0, 1.0, 0.0]), 0.05, 0.01, 12.0];
        let mut bubble = spawned([0.0; 3], [0.0; 3], data);
        let mut frames = Vec::new();
        while step(&Bubble, &mut bubble) {
            frames.push(bubble.frame);
        }
        assert_eq!(frames, [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3]);
        assert!(bubble.position[1] > 0.3, "{:?}", bubble.position);
        assert_eq!(bubble.rgba, [0.0, 1.0, 0.0, ALPHA]);
    }

    #[test]
    fn froth_stays_and_froth_that_runs_down_sinks_straight() {
        let end = |speed: f32| {
            let mut froth = spawned([0.0; 3], [0.0; 3], [0.0, 0.05, speed, 12.0]);
            while step(&Bubble, &mut froth) {}
            froth.position
        };
        assert_eq!(end(0.0), [0.0; 3]);
        let [x, y, z] = end(-0.005);
        assert!((x, z) == (0.0, 0.0) && y < -0.1);
    }

    #[test]
    fn a_burst_shows_a_sprite_a_tick_for_31_ticks() {
        let mut burst = spawned([1.0; 3], [0.0; 3], [1.2, 0.0, 0.0, 0.0]);
        let mut frames = Vec::new();
        while step(&Burst, &mut burst) {
            frames.push(burst.frame);
        }
        assert_eq!(frames, (1..=31).collect::<Vec<u32>>());
        assert_eq!((burst.position, burst.size), ([1.0; 3], 1.2));
    }

    #[test]
    fn smoke_winds_from_the_top_to_the_floor() {
        let mut smoke = spawned([8.0, 65.0, 8.0], [0.0; 3], [1.5, 90.0, 64.0, 0.2]);
        let mut path = Vec::new();
        while step(&SmokeSpiral, &mut smoke) {
            path.push((smoke.previous, smoke.position));
        }
        assert!((20..30).contains(&path.len()));
        assert!(path.windows(2).all(|pair| pair[0].1 == pair[1].0));
        assert!(path[0].1[1] > 66.0);
        assert!(near(path[path.len() - 1].1[1], 64.1));
        for (_, [x, y, z]) in path {
            let away = ((x - 8.0).powi(2) + (y - 65.0).powi(2) + (z - 8.0).powi(2)).sqrt();
            assert!(near(away, 1.5) || near(y, 64.1));
        }
    }

    #[test]
    fn the_spiral_goes_around_twice() {
        let on = |way: f32, [x, y, z]: [f32; 3]| {
            let at = spiral(0.0, way);
            [x, y, z]
                .iter()
                .zip(at)
                .all(|(a, b)| near((*a).into(), b.into()))
        };
        assert!(on(0.0, [0.0, 1.0, 0.0]));
        assert!(on(0.5, [0.0, 0.0, 1.0]));
        assert!(on(1.0, [0.0, -1.0, 0.0]));
    }

    #[test]
    fn a_rune_lights_up_goes_out_and_sinks() {
        let mut rune = rune(0);
        let mut alphas = Vec::new();
        while rune.tick() {
            alphas.push(rune.alpha);
        }
        assert_eq!(alphas.len(), 30);
        assert_eq!((alphas[0], alphas[3], alphas[6]), (0.0, 0.5, 1.0));
        assert!(near(alphas[15].into(), 0.5) && alphas[29] < 0.04);
        // 0.0012 more each tick, for 31 ticks.
        assert!(near(rune.fallen[1], 0.0012 * 496.0));
        rune.alpha = 1.0;
        assert_eq!(rune.color(), 0x80FF_0080);
    }

    #[test]
    fn a_rune_stands_just_off_each_side_of_its_block() {
        // Which axis, and where on it, by the quarter turn.
        let sides = [(2, -0.01), (0, -0.01), (2, 1.01), (0, 1.01)];
        for (side, (axis, at)) in (0..).zip(sides) {
            let corners = rune(side).corners(1.0);
            assert!(corners.iter().all(|corner| near(corner[axis], at)));
            assert!(near(corners[0][1], 0.75) && near(corners[1][1], 0.45));
            assert_eq!(corners[0][1], corners[3][1]);
        }
        // From the north, east is on the left; the offset moves it west.
        let [left, .., right] = rune(0).corners(1.0);
        assert!(near(left[0], 0.35) && near(right[0], 0.05));
    }

    #[test]
    fn a_rune_takes_its_own_cell_of_the_sheet() {
        let [first, _, last, _] = rune(0).uv();
        assert_eq!(first, [0.5, 0.25]);
        assert!(last[0] < 0.75 && last[1] < 0.5);
    }

    #[test]
    fn bubbles_keep_off_the_rim() {
        assert!((0..3).all(|i| near(over([1, 2, 3], [0.0, 0.5, 0.0])[i], [1.2, 2.5, 3.2][i])));
        assert!((0..3).all(|i| near(over([1, 2, 3], [1.0, 0.5, 1.0])[i], [1.8, 2.5, 3.8][i])));
    }
}
