//! The cartographer as a player sees it: its model, and what it shows to one who looks at it.
//!
//! The engine asks no renderer for an entity a mod declares in a window that is connected to a
//! server, and in single player it is too: so all of it is drawn as a part of the world.

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::maps::cartographer::{CLIENT, Step, block};
use ox::maps::cartographer_draw::*;
use ox::maps::record::chunk_corner;

use super::cartographer::KEPT;
use crate::glider::render::light;

/// The body's pipeline and the eye's, each with its picture.
const PIPELINES: [[&str; 2]; 2] = [
    ["openblocks:cartographer", "openblocks:models/cartographer"],
    ["openblocks:cartographer_eye", "minecraft:item/ender_eye"],
];
/// Solid where the picture is, and nothing where it is clear.
const SHADER: &str = "openblocks:hang_glider";
/// One picture in ten lacks what it shows.
const FLICKER: f32 = 0.1;

/// A cartographer as this window sees it.
#[derive(Clone, Copy)]
struct Seen {
    /// Where it is drawn at the last tick and at this one: it follows the server's.
    before: [f64; 3],
    now: [f64; 3],
    eye: Eye,
}

static SEEN: LazyLock<Mutex<HashMap<u32, Seen>>> = LazyLock::new(Mutex::default);
/// The plain faces of this picture, until water and glass are drawn.
static SHOWN: Mutex<Vec<WorldQuad>> = Mutex::new(Vec::new());
static LOADED: Mutex<Option<[RenderPipelineRef; 2]>> = Mutex::new(None);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for [id, sprite] in PIPELINES {
        let [Ok(id), Ok(sprite), Ok(shader)] = [id, sprite, SHADER].map(Identifier::parse) else {
            continue;
        };
        let (blend, depth) = (PipelineBlend::Translucent, WorldDepth::Tested);
        event.pipelines.push(
            RenderPipeline::new(id, shader, blend, depth)
                .textured(PipelineTexture::Sprite(sprite))
                .writes_depth()
                // A pack that breaks a picture must not stop the game.
                .optional(),
        );
    }
}

/// At the start and after each reload, which makes the old ones useless.
pub fn resources_loaded(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let find = |id: &str| {
        let found = assets.render_pipeline(&Identifier::parse(id).ok()?);
        found
            .inspect_err(|error| log::warn!("no cartographer is seen, {id}: {error:?}"))
            .ok()
    };
    let [body, eye] = PIPELINES.map(|[id, _]| find(id));
    *lock(&LOADED) = body.zip(eye).map(|(body, eye)| [body, eye]);
}

pub fn left_the_world() {
    lock(&SEEN).clear();
    lock(&SHOWN).clear();
}

pub fn client_tick_post(host: &dyn ClientHost) {
    let rows = match host.query(&KEPT) {
        Ok(rows) => rows,
        Err(error) => {
            log::debug!("no cartographer is seen: {error:?}");
            return;
        }
    };
    let there = rows.iter().flatten().filter_map(|row| {
        let AttachmentHolder::Entity(entity) = row.holder else {
            return None;
        };
        Some((entity.id(), entity.position(host)?))
    });
    let there: Vec<_> = there.collect();
    let mut seen = lock(&SEEN);
    let mut now = HashMap::with_capacity(there.len());
    for (id, at) in there {
        let one = match seen.remove(&id) {
            Some(last) => Seen {
                before: last.now,
                now: match CLIENT.step(last.now, at) {
                    Step::Jump => at,
                    Step::Move(way) => std::array::from_fn(|i| last.now[i] + way[i]),
                },
                eye: last.eye,
            },
            None => Seen {
                before: at,
                now: at,
                eye: Eye::default(),
            },
        };
        now.insert(id, one);
    }
    *seen = now;
}

/// From 0 to 1, for looks only.
fn random() -> f32 {
    (RandomState::new().hash_one(0) >> 40) as f32 / (1_u32 << 24) as f32
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    match event.stage {
        RenderLevelStage::AfterOpaqueBlocks => draw(host, event),
        RenderLevelStage::AfterTranslucentBlocks => {
            let shown = std::mem::take(&mut *lock(&SHOWN));
            if !shown.is_empty()
                && let Err(error) = event.draw.quads(&shown)
            {
                log::debug!("what a cartographer shows is not drawn: {error:?}");
            }
        }
        _ => {}
    }
}

fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let Some(pipelines) = *lock(&LOADED) else {
        return;
    };
    let (eyes, part) = (event.view.camera, f64::from(event.view.partial_tick));
    let near: Vec<(u32, [f64; 3], Eye)> = lock(&SEEN)
        .iter_mut()
        .filter_map(|(id, seen)| {
            let at: [f64; 3] =
                std::array::from_fn(|i| seen.before[i] + (seen.now[i] - seen.before[i]) * part);
            let away: f64 = at.iter().zip(eyes).map(|(a, b)| (a - b).powi(2)).sum();
            (away < SEEN_FROM * SEEN_FROM).then(|| {
                seen.eye.frame(random);
                (*id, at, seen.eye)
            })
        })
        .collect();
    if near.is_empty() {
        return;
    }
    let target = match host.crosshair_target() {
        Some(CrosshairTarget::Entity { entity, .. }) => Some(entity),
        _ => None,
    };
    let mut plain = Vec::new();
    let mut quads = [Vec::new(), Vec::new()];
    for (id, at, eye) in near {
        let light = light(host, at).unwrap_or(1.0);
        for (quads, faces) in quads.iter_mut().zip(model(&eye)) {
            quads.extend(faces.iter().map(|(corners, part)| {
                let bright = light * shade(corners);
                quad(ox::maps::cartographer_draw::at(*corners, at), *part, bright)
            }));
        }
        let target = target.filter(|target| target.id() == id && random() >= FLICKER);
        if let Some(target) = target {
            show(host, target, at, &mut plain, &mut quads[0]);
        }
    }
    for (pipeline, quads) in pipelines.into_iter().zip(&quads) {
        if let Err(error) = event.draw.pipeline_quads(pipeline, quads) {
            log::debug!("a cartographer is not drawn: {error:?}");
        }
    }
    *lock(&SHOWN) = plain;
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

/// The beam and its picture: the chunks of its map, or where a map would begin.
fn show(
    host: &dyn ClientHost,
    target: EntityRef,
    at: [f64; 3],
    plain: &mut Vec<WorldQuad>,
    sheet: &mut Vec<PipelineQuad>,
) -> Option<()> {
    let [yaw, _] = host.local_player()?.entity().rotation(host)?;
    let towards = quarter(yaw);
    let rows = host.query(&KEPT).ok()?;
    let kept = rows.get(AttachmentHolder::Entity(target)).ok()??;
    let mut faces = beam();
    if kept.mapping {
        faces.extend(chunks(&kept.done));
    } else {
        let (corners, part) = base();
        sheet.push(quad(placed(corners, at, towards), part, 1.0));
        faces.extend(text(block(at).map(chunk_corner)));
    }
    let faces = faces.into_iter().map(|(corners, colour)| {
        WorldQuad::new(placed(corners, at, towards), colour, WorldDepth::Tested)
    });
    plain.extend(faces);
    Some(())
}
