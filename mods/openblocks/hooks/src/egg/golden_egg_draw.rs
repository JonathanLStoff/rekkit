use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::egg::golden_egg::GOLDEN_EGG;
use ox::egg::golden_egg_draw::{
    BOXES, Motion, TEXTURE, beam_strength, faces, ghost, lifted, placed, spun, star,
};
use ox::egg::golden_egg_stages::Stage;
use rekkit_hooks::model_box::{ModelBox, Quad};

use crate::glider::render::light;

const SPRITE: &str = "openblocks:models/egg";
const GHOST: &str = "openblocks:egg_ghost";
const GHOST_SHADER: &str = "openblocks:sprite";
const STAR: &str = "openblocks:egg_star";
const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];

type Seen = (Motion, Stage);

static EGGS: LazyLock<Mutex<HashMap<[i32; 3], Seen>>> = LazyLock::new(Mutex::default);
static LOADED: Mutex<[Option<RenderPipelineRef>; 2]> = Mutex::new([None; 2]);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    let ids = [GHOST, GHOST_SHADER, SPRITE, STAR, STAR].map(Identifier::parse);
    let [Ok(ghost), Ok(shader), Ok(sprite), Ok(star), Ok(beams)] = ids else {
        return;
    };
    let (blend, depth) = (PipelineBlend::Additive, WorldDepth::Tested);
    let ghost = RenderPipeline::new(ghost, shader, blend, depth)
        .textured(PipelineTexture::Sprite(sprite))
        .optional();
    event.pipelines.push(ghost);
    let star = RenderPipeline::new(star, beams, blend, depth).optional();
    event.pipelines.push(star);
}

pub fn resources_loaded(host: &dyn ClientHost) {
    let assets = host.render_assets();
    *lock(&LOADED) = [GHOST, STAR].map(|id| {
        let found = Identifier::parse(id).map(|id| assets.render_pipeline(&id));
        match found {
            Ok(Ok(pipeline)) => Some(pipeline),
            other => {
                log::warn!("a floating egg has no {id}: {other:?}");
                None
            }
        }
    });
}

pub fn left_the_world() {
    lock(&EGGS).clear();
}

pub fn tick(pos: [i32; 3], stage: Stage) {
    let mut eggs = lock(&EGGS);
    let (motion, last) = eggs.entry(pos).or_default();
    motion.tick(stage);
    *last = stage;
}

pub fn client_tick_post(host: &dyn ClientHost) {
    let places: Vec<_> = lock(&EGGS).keys().copied().collect();
    if places.is_empty() {
        return;
    }
    let level = host
        .local_player()
        .and_then(|player| player.entity().level(host));
    for pos in places {
        let block = level.and_then(|level| level.block(host, pos));
        if block.is_none_or(|block| block.id(host) != GOLDEN_EGG) {
            lock(&EGGS).remove(&pos);
        }
    }
}

pub fn reach(bounds: &mut [f32; 6]) {
    *bounds = [-30.0, -30.0, -30.0, 31.0, 36.0, 31.0];
}

fn boxes() -> impl Iterator<Item = Quad> {
    BOXES.into_iter().flat_map(|(at, size, offset)| {
        let shape = ModelBox {
            texture: TEXTURE,
            ..ModelBox::new(at, size, offset)
        };
        shape.quads()
    })
}

pub fn draw(pos: [i32; 3], draw: &mut dyn BlockEntityDrawContext) {
    let motion = lock(&EGGS).get(&pos).copied().unwrap_or_default().0;
    let partial = draw.partial();
    draw.push();
    draw.translate([0.5, 1.0, 0.5]);
    draw.rotate_about(X, 180.0, [0.0; 3]);
    draw.translate([0.0, -lifted(motion.risen(partial)), 0.0]);
    draw.rotate_about(Y, motion.turned(partial) % 360.0, [0.0; 3]);
    for (corners, uv) in boxes() {
        draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
    }
    draw.pop();
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterTranslucentBlocks {
        return;
    }
    let eggs: Vec<_> = lock(&EGGS)
        .iter()
        .filter(|(_, (_, stage))| stage.shines())
        .map(|(&pos, &(motion, _))| (pos, motion))
        .collect();
    if eggs.is_empty() {
        return;
    }
    let (partial, eye) = (event.view.partial_tick, event.view.camera);
    let (mut ghosts, mut beams) = (Vec::new(), Vec::new());
    for (pos, motion) in eggs {
        let (turned, risen) = (motion.turned(partial), motion.risen(partial));
        let bright = light(host, pos.map(f64::from)).unwrap_or(1.0);
        ghosts.extend(ghost_of(pos, turned, risen, bright, eye));
        beams.extend(star_of(pos, turned, risen, eye));
    }
    let [ghost, star] = *lock(&LOADED);
    for (pipeline, quads) in [(ghost, ghosts), (star, beams)] {
        if let Some(pipeline) = pipeline.filter(|_| !quads.is_empty())
            && let Err(error) = event.draw.pipeline_quads(pipeline, &quads)
        {
            log::debug!("a floating egg's light is not drawn: {error:?}");
        }
    }
}

fn ghost_of(
    pos: [i32; 3],
    turned: f32,
    risen: f32,
    bright: f32,
    eye: [f64; 3],
) -> impl Iterator<Item = PipelineQuad> {
    let (up, size, strength) = ghost(risen);
    let [grey, alpha] = [bright, strength].map(|part| (part.clamp(0.0, 1.0) * 255.0) as u32);
    let colour = alpha << 24 | grey << 16 | grey << 8 | grey;
    boxes().filter_map(move |(corners, uv)| {
        let corners = corners.map(|[x, y, z]| {
            let at = spun([x * size, y * size - up, z * size], turned);
            placed(at, pos, risen)
        });
        let [left, top, right, bottom] = uv.map(|edge| edge / 16.0);
        let uv = [[left, top], [left, bottom], [right, bottom], [right, top]];
        let [a, b, c, _] = corners;
        faces([a, b, c], eye).then(|| PipelineQuad::new(corners, uv, colour))
    })
}

fn star_of(
    pos: [i32; 3],
    turned: f32,
    risen: f32,
    eye: [f64; 3],
) -> impl Iterator<Item = PipelineQuad> {
    let strength = (beam_strength(risen) * 255.0) as u32;
    let colour = strength << 24 | 0x00FF_FFFF;
    star(turned, risen).into_iter().filter_map(move |beam| {
        let [root, a, b] = beam.map(|[x, y, z]| placed([x, y + 0.5, z], pos, risen));
        let uv = [[0.0; 2], [1.0, 0.0], [1.0, 0.0], [1.0, 0.0]];
        faces([root, a, b], eye).then(|| PipelineQuad::new([root, a, b, b], uv, colour))
    })
}
