//! The flying eye as a player sees it (`EntityGoldenEyeRenderer`), and the portal's sparks about it.
//!
//! The engine asks no renderer for an entity a mod declares: so it is drawn as a part of the world.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use ox::eye::flight::{CLIENT, Step};
use ox::eye::golden_eye_render::faces;
use ox::maps::cartographer_draw::{at, shade};

use super::golden_eye_entity::KEPT;
use crate::glider::render::light;

const PIPELINE: &str = "openblocks:golden_eye";
const SPRITE: &str = "openblocks:item/golden_eye";
/// Solid where the picture is, and nothing where it is clear.
const SHADER: &str = "openblocks:hang_glider";

/// An eye as this window sees it.
#[derive(Clone, Copy)]
struct Seen {
    /// Where it is drawn at the last tick and at this one: it follows the server's.
    before: [f64; 3],
    now: [f64; 3],
    turned: [f32; 2],
}

static SPARK: OnceLock<ParticleKey> = OnceLock::new();
static SEEN: LazyLock<Mutex<HashMap<u32, Seen>>> = LazyLock::new(Mutex::default);
/// The time of the world at the last tick.
static LAST: Mutex<Option<i64>> = Mutex::new(None);
static LOADED: Mutex<Option<RenderPipelineRef>> = Mutex::new(None);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = SPARK.set(r.particle_key("minecraft:portal"));
}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    let [Ok(id), Ok(sprite), Ok(shader)] = [PIPELINE, SPRITE, SHADER].map(Identifier::parse) else {
        return;
    };
    let (blend, depth) = (PipelineBlend::Translucent, WorldDepth::Tested);
    event.pipelines.push(
        RenderPipeline::new(id, shader, blend, depth)
            .textured(PipelineTexture::Sprite(sprite))
            .writes_depth()
            // A pack that breaks the picture must not stop the game.
            .optional(),
    );
}

/// At the start and after each reload, which makes the old one useless.
pub fn resources_loaded(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let found = Identifier::parse(PIPELINE).map(|id| assets.render_pipeline(&id));
    *lock(&LOADED) = match found {
        Ok(Ok(pipeline)) => Some(pipeline),
        other => {
            log::warn!("no flying golden eye is seen: {other:?}");
            None
        }
    };
}

pub fn left_the_world() {
    lock(&SEEN).clear();
}

pub fn client_tick_post(host: &mut dyn ClientHost) {
    let there: Vec<_> = match host.query(&KEPT) {
        Ok(rows) => rows
            .iter()
            .flatten()
            .filter_map(|row| {
                let AttachmentHolder::Entity(eye) = row.holder else {
                    return None;
                };
                Some((eye.id(), eye.position(&*host)?, row.value.turned))
            })
            .collect(),
        Err(error) => {
            log::debug!("no flying golden eye is seen: {error:?}");
            return;
        }
    };
    let mut now = HashMap::with_capacity(there.len());
    {
        let mut seen = lock(&SEEN);
        for (id, at, turned) in there {
            let before = seen.remove(&id).map_or(at, |last| last.now);
            let at = match CLIENT.step(before, at) {
                Step::Jump => at,
                Step::Move(way) => std::array::from_fn(|i| before[i] + way[i]),
            };
            let one = Seen {
                before,
                now: at,
                turned,
            };
            now.insert(id, one);
        }
        seen.clone_from(&now);
    }
    let time = host
        .local_player()
        .and_then(|player| player.entity().level(&*host)?.game_time(&*host));
    // While time stands still nothing sparkles.
    let last = std::mem::replace(&mut *lock(&LAST), time);
    if let (Some(&spark), Some(time)) = (SPARK.get(), time.filter(|_| time != last)) {
        for (id, one) in now {
            sparkle(host, spark, time ^ i64::from(id) << 32, one.now);
        }
    }
}

/// One spark a tick, half a block below it.
fn sparkle(host: &mut dyn ClientHost, spark: ParticleKey, seed: i64, [x, y, z]: [f64; 3]) {
    let mut random = LegacyRandom::new(seed.wrapping_mul(0x9E37_79B9));
    let mut away = || random.next_gaussian() * 0.3;
    let at = [
        x + away() - 0.15,
        y - 0.5 + away() - 0.15,
        z - away() - 0.15,
    ];
    host.add_particle(&ParticleOptions::simple(spark), at, [0.0; 3]);
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterOpaqueBlocks {
        return;
    }
    let Some(pipeline) = *lock(&LOADED) else {
        return;
    };
    let part = f64::from(event.view.partial_tick);
    let seen: Vec<Seen> = lock(&SEEN).values().copied().collect();
    let mut quads = Vec::new();
    for Seen {
        before,
        now,
        turned,
    } in seen
    {
        let place: [f64; 3] = std::array::from_fn(|i| before[i] + (now[i] - before[i]) * part);
        let light = light(host, place).unwrap_or(1.0);
        quads.extend(faces(turned).into_iter().map(|(corners, picture)| {
            let bright = light * shade(&corners);
            quad(at(corners, place), picture, bright)
        }));
    }
    if quads.is_empty() {
        return;
    }
    if let Err(error) = event.draw.pipeline_quads(pipeline, &quads) {
        log::debug!("a flying golden eye is not drawn: {error:?}");
    }
}

/// A face with its part of the picture, in sixteenths, and its brightness from 0 to 1.
fn quad(corners: [[f64; 3]; 4], part: [f32; 4], bright: f32) -> PipelineQuad {
    let [left, top, right, bottom] = part.map(|edge| edge / 16.0);
    let grey = (bright.clamp(0.0, 1.0) * 255.0) as u32;
    PipelineQuad::new(
        corners,
        [[left, top], [left, bottom], [right, bottom], [right, top]],
        0xFF00_0000 | grey << 16 | grey << 8 | grey,
    )
}
