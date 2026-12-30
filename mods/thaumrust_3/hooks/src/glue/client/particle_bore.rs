//! Glue for the arcane bore's particles: crumbs of the block it digs and sparkles, which fly to it and vanish there.
//!
//! The sparkle is a particle of the engine. No particle of a mod's own can show a block's texture, and the
//! game's block particle only falls: the crumbs are kept here, moved by `client_tick` and drawn by `draw`
//! with a pipeline that reads their texels from a buffer.

use super::particle_light::pack;
use super::particles::{self, BORE_SPARKLE};
use mod_api::*;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How many particles a dug block gives, before the setting.
const COUNT: i32 = 10;
/// How far they are seen, on fancy graphics; the engine has no fast ones. It ends its own at 32.
const SIGHT: f64 = 64.0;
const MOST_SPEED: f64 = 0.35;
/// The grey a crumb's texture is darkened by.
const CRUMB_SHADE: f32 = 0.6;

/// `register_particle_providers`, for the type of this file.
pub fn providers(event: &mut RegisterParticleProvidersEvent<'_>) {
    event
        .providers
        .register(BORE_SPARKLE.into(), Arc::new(BoreSparkle));
}

/// What a bore's client does when it has dug `state` at `pos` (`TileArcaneBore#b`, without the sound):
/// `ClientProxy#boreDigFx` as often as the setting says. `mouth` is the place before the bore's head.
pub fn bore_dig(host: &mut dyn ClientHost, pos: [i32; 3], state: BlockState, mouth: [i32; 3]) {
    let target = mouth.map(|v| f64::from(v) + 0.5);
    for _ in 0..particles::count_here(host, COUNT) {
        let off: [f32; 3] = particles::draws();
        let at = std::array::from_fn(|i| f64::from(pos[i]) + f64::from(off[i]));
        if !particles::in_sight(host, at, SIGHT) {
            continue;
        }
        let velocity = std::array::from_fn(|_| particles::gaussian() * 0.01);
        if particles::below(10) == 0 {
            let [scale] = particles::draws();
            let [x, y, z] = std::array::from_fn(|i| (target[i] - at[i]) as f32);
            let data = [x, y, z, scale * 0.5 + 0.5];
            particles::add(host, BORE_SPARKLE, data, at, velocity);
        } else {
            add_crumb(host, pos, state, at, target, velocity);
        }
    }
}

// Their motion, the same for both.

/// Their ticks, by the way to go: three a block, give or take half.
fn lifetime(from: [f64; 3], to: [f64; 3]) -> i32 {
    let base = (distance(from, to) * 3.0) as i32;
    if base < 1 {
        return 0;
    }
    base / 2 + particles::below(base)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let square: f64 = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum();
    square.sqrt()
}

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}

/// After a move: slows down a little and pulls towards `target`, harder within four blocks of it.
/// Says how much of its size it keeps.
fn pull(at: [f64; 3], velocity: &mut [f64; 3], target: [f64; 3]) -> f32 {
    let away = distance(at, target);
    let (strength, kept) = if away < 4.0 { (0.6, 0.9) } else { (0.3, 1.0) };
    for i in 0..3 {
        let way = (target[i] - at[i]) / away.max(f64::MIN_POSITIVE);
        velocity[i] = (velocity[i] * 0.985 + way * strength).clamp(-MOST_SPEED, MOST_SPEED);
    }
    kept
}

/// `state`: the way to its target, then its size. From the first tick on the first three are the target itself.
struct BoreSparkle;
impl ParticleProvider for BoreSparkle {
    fn tick(&self, particle: &mut ModParticle) {
        if particle.age == 1 {
            for i in 0..3 {
                particle.state[i] += particle.position[i];
            }
            let [x, y, z, _] = particle.state;
            particle.lifetime = lifetime(particle.position, [x, y, z]);
            let [green] = particles::draws();
            particle.rgba = [0.2, 0.6 + green * 0.3, 0.2, 1.0];
        }
        let [x, y, z, _] = particle.state;
        let target = [x, y, z];
        if particle.age > particle.lifetime || cell(particle.position) == cell(target) {
            particle.removed = true;
            return;
        }
        for (at, v) in particle.position.iter_mut().zip(particle.velocity) {
            *at += v;
        }
        let kept = pull(particle.position, &mut particle.velocity, target);
        particle.state[3] *= f64::from(kept);
        let bob = (particle.age as f32 / 3.0).sin() * 0.5 + 1.0;
        particle.size = 0.1 * particle.state[3] as f32 * bob;
        particle.frame = particle.age as u32 % 16;
    }
}

// The crumbs.

const PIPELINE: &str = "thaumrust_3:crumbs";
/// The name the shader reads the texels by.
const BUFFER: &str = "crumbs";
/// A quarter of the quads all mods share in a view.
const MOST_CRUMBS: usize = 1024;
/// A crumb shows a quarter of its texture each way: this many texels of sixteen.
const TEXELS: usize = 4;
const CRUMB_BYTES: usize = TEXELS * TEXELS * 4;
/// A texel that is a hole.
const HOLE: f32 = -1.0;
/// The blocks whose textures are kept.
const MOST_LOOKS: usize = 128;

type Patch = [[f32; TEXELS]; TEXELS];

struct Crumb {
    at: [f64; 3],
    previous: [f64; 3],
    velocity: [f64; 3],
    target: [f64; 3],
    age: i32,
    lifetime: i32,
    scale: f32,
    rgb: [f32; 3],
    light: f32,
    patch: Patch,
}

impl Crumb {
    /// False once it is there or its time is over. `solid`: whether a place is inside a block.
    fn tick(&mut self, solid: &dyn Fn([f64; 3]) -> bool) -> bool {
        self.previous = self.at;
        if self.age >= self.lifetime || cell(self.at) == cell(self.target) {
            return false;
        }
        self.age += 1;
        // One that starts inside a block, as the dug one may still be there, gets out of it.
        let stuck = solid(self.at);
        for i in [1, 0, 2] {
            let mut to = self.at;
            to[i] += self.velocity[i];
            if !stuck && solid(to) {
                self.velocity[i] = 0.0;
            } else {
                self.at = to;
            }
        }
        self.scale *= pull(self.at, &mut self.velocity, self.target);
        true
    }

    fn place(&self, partial: f32) -> [f64; 3] {
        let partial = f64::from(partial);
        std::array::from_fn(|i| self.previous[i] + (self.at[i] - self.previous[i]) * partial)
    }

    /// Its corners on a view whose right and up are given: top left, bottom left, bottom right, top right.
    fn corners(&self, center: [f64; 3], [right, up]: [[f64; 3]; 2]) -> [[f64; 3]; 4] {
        let half = 0.1 * f64::from(self.scale);
        [[-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0], [1.0, 1.0]]
            .map(|[x, y]| std::array::from_fn(|i| center[i] + (right[i] * x + up[i] * y) * half))
    }

    fn color(&self) -> u32 {
        0xFF00_0000 | pack(self.rgb.map(|c| c * self.light)) as u32
    }
}

/// The rows of the buffer the crumb drawn as number `index` has, for each corner. Just inside their edges.
fn uv(index: usize) -> [[f32; 2]; 4] {
    let (near, far) = (0.01, TEXELS as f32 - 0.01);
    let row = (index * TEXELS) as f32;
    [
        [near, row + near],
        [near, row + far],
        [far, row + far],
        [far, row + near],
    ]
}

/// One side of a block: its texture as 16 x 16 packed colours, and its tint index.
#[derive(Clone)]
struct Side {
    texels: Arc<[f32]>,
    tint_index: i32,
}

impl Side {
    /// Four by four texels from `column` and `row`.
    fn patch(&self, column: usize, row: usize) -> Patch {
        std::array::from_fn(|y| std::array::from_fn(|x| self.texels[(row + y) * 16 + column + x]))
    }
}

/// A square picture of RGBA bytes, of any size, as 16 x 16 packed colours. None if it is not square.
fn texels(rgba: &[u8]) -> Option<Arc<[f32]>> {
    let edge = (rgba.len() / 4).isqrt();
    if edge == 0 || edge * edge * 4 != rgba.len() {
        return None;
    }
    let texel = |i: usize| {
        let [x, y] = [i % 16, i / 16].map(|v| (v * 2 + 1) * edge / 32);
        let at = (y * edge + x) * 4;
        if rgba[at + 3] < 26 {
            return HOLE;
        }
        let [r, g, b] = [0, 1, 2].map(|c| u32::from(rgba[at + c]));
        (r << 16 | g << 8 | b) as f32
    };
    Some((0..256).map(texel).collect())
}

struct Crumbs {
    dimension: String,
    flying: Vec<Crumb>,
    pipeline: Option<RenderPipelineRef>,
    /// The six sides of the blocks dug so far; a side with nothing to show is None.
    looks: Vec<(BlockState, [Option<Side>; 6])>,
}

impl Crumbs {
    /// The crumbs of another dimension are gone.
    fn enter(&mut self, dimension: &str) {
        if self.dimension != dimension {
            self.dimension = dimension.into();
            self.flying.clear();
        }
    }

    fn side(&mut self, host: &dyn ClientHost, state: BlockState, side: usize) -> Option<Side> {
        let known = self.looks.iter().position(|(of, _)| *of == state);
        let known = known.unwrap_or_else(|| {
            if self.looks.len() >= MOST_LOOKS {
                self.looks.clear();
            }
            self.looks.push((state, look(host, state)));
            self.looks.len() - 1
        });
        self.looks[known].1[side].clone()
    }
}

fn crumbs() -> MutexGuard<'static, Crumbs> {
    static CRUMBS: Mutex<Crumbs> = Mutex::new(Crumbs {
        dimension: String::new(),
        flying: Vec::new(),
        pipeline: None,
        looks: Vec::new(),
    });
    CRUMBS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reads a block's textures. Slow, as the engine unpacks all of them for it: once a block.
fn look(host: &dyn ClientHost, state: BlockState) -> [Option<Side>; 6] {
    let Some(sprites) = host.block_sprites(&[state]).into_iter().next().flatten() else {
        return Default::default();
    };
    // A side without a face, as all of a flower's, shows what breaking the block does.
    let shown: [Option<(SpriteRef, i32)>; 6] = std::array::from_fn(|side| {
        let face = sprites.sides[side].first();
        let face = face.map(|face| (face.sprite, face.tint_index));
        face.or_else(|| sprites.particle.map(|sprite| (sprite, 0)))
    });
    let wanted: Vec<SpriteRef> = shown.iter().flatten().map(|(sprite, _)| *sprite).collect();
    let mut pixels = match host.sprite_pixels(&wanted) {
        Ok(pixels) => pixels.into_iter(),
        Err(error) => {
            log::error!("no crumbs of {state:?}: {error}");
            return Default::default();
        }
    };
    shown.map(|shown| {
        let (_, tint_index) = shown?;
        let texels = texels(&pixels.next()??)?;
        Some(Side { texels, tint_index })
    })
}

fn add_crumb(
    host: &dyn ClientHost,
    pos: [i32; 3],
    state: BlockState,
    at: [f64; 3],
    target: [f64; 3],
    velocity: [f64; 3],
) {
    let mut crumbs = crumbs();
    crumbs.enter(host.dimension());
    if crumbs.flying.len() >= MOST_CRUMBS {
        return;
    }
    let Some(side) = crumbs.side(host, state, particles::below(6) as usize) else {
        return;
    };
    let tint = host.block_tint_color(state, side.tint_index, pos);
    let [scale] = particles::draws();
    let [column, row] = std::array::from_fn(|_| particles::below(13) as usize);
    crumbs.flying.push(Crumb {
        at,
        previous: at,
        velocity,
        target,
        age: 0,
        lifetime: lifetime(at, target),
        scale: scale * 0.3 + 0.4,
        rgb: shade(tint),
        light: light(host, at),
        patch: side.patch(column, row),
    });
}

/// What a crumb's texture is multiplied by, for its block's tint.
fn shade(tint: Option<u32>) -> [f32; 3] {
    let tint = tint.unwrap_or(0xFF_FFFF);
    [16, 8, 0].map(|shift| CRUMB_SHADE * f32::from((tint >> shift) as u8) / 255.0)
}

/// How bright the world is at a place, 0 to 1.
fn light(host: &dyn ClientHost, at: [f64; 3]) -> f32 {
    let Some(level) = host.level(host.dimension()) else {
        return 1.0;
    };
    let of = |layer| level.brightness(host, layer, cell(at));
    // A place that is not loaded has no light to read.
    let (Some(block), Some(sky)) = (of(LightLayer::Block), of(LightLayer::Sky)) else {
        return 1.0;
    };
    brightness(block.max(sky - level.get_sky_darken(host).unwrap_or(0)))
}

/// The game's curve from a light level of 0 to 15.
fn brightness(level: i32) -> f32 {
    let part = level.clamp(0, 15) as f32 / 15.0;
    part / (4.0 - 3.0 * part) * 0.96 + 0.04
}

fn solid(host: &dyn ClientHost, at: [f64; 3]) -> bool {
    let pos = cell(at);
    let inside = |of: &[f64; 6]| {
        (0..3).all(|i| {
            let local = at[i] - f64::from(pos[i]);
            of[i] <= local && local < of[i + 3]
        })
    };
    host.block_collision(pos).iter().any(inside)
}

/// `client_tick_post`. Nothing moves while the game is paused.
pub fn client_tick(host: &dyn ClientHost) {
    let mut crumbs = crumbs();
    if host.local_player().is_none() {
        crumbs.flying.clear();
    }
    if crumbs.flying.is_empty() || host.is_paused() {
        return;
    }
    crumbs.enter(host.dimension());
    crumbs.flying.retain_mut(|crumb| {
        let lives = crumb.tick(&|at| solid(host, at));
        if lives {
            crumb.light = light(host, crumb.at);
        }
        lives
    });
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    let Ok(id) = Identifier::parse(PIPELINE) else {
        return;
    };
    let blend = PipelineBlend::Translucent;
    let pipeline = RenderPipeline::new(id.clone(), id, blend, WorldDepth::Tested)
        .reads_buffer(BUFFER, (MOST_CRUMBS * CRUMB_BYTES) as u32);
    event.pipelines.push(pipeline.optional());
}

/// `client_setup` and `client_resources_reloaded`: a reload makes the pipeline and the textures anew.
pub fn resources_loaded(host: &dyn ClientHost) {
    let found = Identifier::parse(PIPELINE)
        .ok()
        .and_then(|id| host.render_assets().render_pipeline(&id).ok());
    if found.is_none() {
        log::error!("no pipeline {PIPELINE}: the bore's crumbs are not drawn");
    }
    let mut crumbs = crumbs();
    crumbs.pipeline = found;
    crumbs.looks.clear();
}

/// `submit_custom_geometry`.
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let crumbs = crumbs();
    let Some(pipeline) = crumbs.pipeline.filter(|_| !crumbs.flying.is_empty()) else {
        return;
    };
    let Some(camera) = host.camera() else {
        return;
    };
    let axes = axes(&camera.view);
    let partial = event.view.partial_tick;
    let eye = event.view.camera;
    let placed = crumbs.flying.iter();
    let mut placed: Vec<_> = placed.map(|crumb| (crumb, crumb.place(partial))).collect();
    // The far ones first: they write no depth.
    placed.sort_by(|(_, a), (_, b)| distance(*b, eye).total_cmp(&distance(*a, eye)));
    let mut bytes = Vec::with_capacity(placed.len() * CRUMB_BYTES);
    let mut quads = Vec::with_capacity(placed.len());
    for (index, (crumb, center)) in placed.into_iter().enumerate() {
        let texels = crumb.patch.iter().flatten();
        bytes.extend(texels.flat_map(|texel| texel.to_le_bytes()));
        let corners = crumb.corners(center, axes);
        quads.push(PipelineQuad::new(corners, uv(index), crumb.color()));
    }
    let drawn = event
        .draw
        .write_pipeline_buffer(pipeline, 0, 0, &bytes)
        .and_then(|()| event.draw.pipeline_quads(pipeline, &quads));
    // Refused only when other mods have used up the view's quads: the crumbs miss a frame.
    if let Err(error) = drawn {
        log::debug!("the crumbs are not drawn: {error:?}");
    }
}

/// The world directions that are right and up on the screen, from a view matrix by columns.
fn axes(view: &[f32; 16]) -> [[f64; 3]; 2] {
    [0, 1].map(|row| [0, 4, 8].map(|column| f64::from(view[column + row])))
}

#[cfg(test)]
mod tests {
    use super::super::particles::tests::{spawned, step};
    use super::*;

    const START: [f64; 3] = [0.5, 64.5, 0.5];
    const MOUTH: [f64; 3] = [10.5, 66.5, 0.5];

    fn crumb() -> Crumb {
        Crumb {
            at: START,
            previous: START,
            velocity: [0.0; 3],
            target: MOUTH,
            age: 0,
            lifetime: 200,
            scale: 0.5,
            rgb: [0.6; 3],
            light: 1.0,
            patch: [[0.0; TEXELS]; TEXELS],
        }
    }

    #[test]
    fn they_live_by_the_way_they_have_to_go() {
        let draw = |_| lifetime([0.0; 3], [10.0, 0.0, 0.0]);
        let lives: Vec<i32> = (0..200).map(draw).collect();
        assert!(lives.iter().all(|ticks| (15..45).contains(ticks)));
        assert!(lives.iter().any(|ticks| *ticks != lives[0]));
        assert_eq!(lifetime([0.0; 3], [0.3, 0.0, 0.0]), 0);
    }

    #[test]
    fn a_crumb_flies_to_the_bore_shrinks_near_it_and_vanishes_there() {
        let mut crumb = crumb();
        let mut ticks = 0;
        while crumb.tick(&|_| false) {
            ticks += 1;
            assert!(crumb.velocity.iter().all(|v| v.abs() <= MOST_SPEED));
            assert!(distance(crumb.at, MOUTH) < 4.0 || crumb.scale == 0.5);
        }
        assert_eq!(cell(crumb.at), cell(MOUTH));
        assert!((25..45).contains(&ticks), "{ticks}");
        assert!(crumb.scale < 0.25);
    }

    #[test]
    fn a_crumb_ends_with_its_time() {
        let mut crumb = crumb();
        crumb.lifetime = 5;
        while crumb.tick(&|_| false) {}
        assert_eq!(crumb.age, 5);
    }

    #[test]
    fn a_crumb_stops_at_a_wall_and_gets_out_of_its_own_block() {
        let mut stopped = crumb();
        while stopped.tick(&|[x, ..]| x >= 5.0) {}
        assert!(stopped.at[0] < 5.0 && stopped.at[0] > 4.5);
        let mut freed = crumb();
        while freed.tick(&|at| cell(at) == [0, 64, 0]) {}
        assert_eq!(cell(freed.at), cell(MOUTH));
    }

    #[test]
    fn a_sparkle_flies_to_the_bore_and_vanishes_there() {
        // Some draw a life too short to get there, as in the original.
        let arrived = (0..100).any(|_| {
            let [x, y, z] = [0, 1, 2].map(|i| (MOUTH[i] - START[i]) as f32);
            let mut sparkle = spawned(START, [0.0; 3], [x, y, z, 1.0]);
            while step(&BoreSparkle, &mut sparkle) {
                let [r, g, b, a] = sparkle.rgba;
                assert!((r, b, a) == (0.2, 0.2, 1.0) && (0.6..=0.9).contains(&g));
                assert_eq!(sparkle.frame, sparkle.age as u32 % 16);
                assert!(sparkle.size > 0.0 && sparkle.size <= 0.15);
            }
            cell(sparkle.position) == cell(MOUTH)
        });
        assert!(arrived);
    }

    #[test]
    fn a_picture_of_any_size_becomes_sixteen_texels_a_side() {
        for edge in [16_usize, 32, 64] {
            // Red counts the columns, green the rows; the last row is a hole.
            let pixel = |i: usize| {
                let [x, y] = [i % edge, i / edge].map(|v| (v * 16 / edge) as u8);
                [x, y, 7, if y == 15 { 0 } else { 255 }]
            };
            let picture: Vec<u8> = (0..edge * edge).flat_map(pixel).collect();
            let side = Side {
                texels: texels(&picture).unwrap(),
                tint_index: -1,
            };
            let patch = side.patch(12, 12);
            let first = [0x0C_0C07, 0x0D_0C07, 0x0E_0C07, 0x0F_0C07];
            assert_eq!(patch[0], first.map(|c| c as f32));
            assert_eq!(patch[3], [HOLE; 4]);
        }
        assert!(texels(&[]).is_none() && texels(&[0; 12]).is_none());
    }

    #[test]
    fn a_crumb_takes_its_blocks_tint_and_the_light() {
        assert_eq!(shade(None), [0.6; 3]);
        let mut crumb = crumb();
        crumb.rgb = shade(Some(0xFF_0000));
        assert_eq!(crumb.color(), 0xFF99_0000);
        crumb.light = 0.5;
        assert!([0xFF4C_0000, 0xFF4D_0000].contains(&crumb.color()));
        assert_eq!(brightness(15), 1.0);
        assert!(brightness(7) < 0.25 && brightness(0) > 0.0);
    }

    #[test]
    fn a_crumb_faces_the_view_and_has_rows_of_its_own() {
        // A view turned to the east: right is south.
        let mut view = [0.0; 16];
        (view[8], view[5], view[2]) = (1.0, 1.0, -1.0);
        let [left, _, right, _] = crumb().corners([0.0; 3], axes(&view));
        assert!((left[2] + 0.05).abs() < 1e-6 && (left[1] - 0.05).abs() < 1e-6);
        assert!((right[2] - 0.05).abs() < 1e-6 && left[0] == 0.0);
        for index in [0, 1, MOST_CRUMBS - 1] {
            let rows = uv(index).map(|[_, v]| v as usize / TEXELS);
            assert_eq!(rows, [index; 4]);
        }
    }
}
