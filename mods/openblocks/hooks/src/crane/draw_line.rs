//! The magnets this window knows, and the lines they hang on.
//!
//! The game asks no renderer for an entity a mod declares, so all of it is drawn as a part of the
//! world.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::crane::draw_line::*;
use ox::maps::cartographer_draw::shade;
use rekkit_hooks::model_box::{ModelBox, Quad};

use super::draw_backpack::{face, find, sheet, wearer_behind_the_eyes};
use super::magnet::SEEN;
use crate::glider::render::light;

const PIPELINE: &str = "openblocks:crane_magnet";
/// How wide a player is.
const PLAYER: f64 = 0.6;

/// A magnet in this window.
#[derive(Clone, Copy, Debug)]
struct Known {
    owner: u32,
    shown: Shown,
}

/// The end of the arm on a player's back, in the picture that is being made.
struct Arm {
    player: u32,
    tip: [f64; 3],
    light: f32,
}

/// By the number of the magnet's entity.
static KNOWN: LazyLock<Mutex<HashMap<u32, Known>>> = LazyLock::new(Mutex::default);
static ARMS: Mutex<Vec<Arm>> = Mutex::new(Vec::new());
static LOADED: Mutex<Option<RenderPipelineRef>> = Mutex::new(None);
/// The plates never change.
static MODEL: LazyLock<Vec<Quad>> = LazyLock::new(|| {
    let plates = PLATES.into_iter().flat_map(|(at, size, offset)| {
        let shape = ModelBox {
            texture: TEXTURE,
            ..ModelBox::new(at, size, offset)
        };
        shape.quads()
    });
    plates.map(mirrored).collect()
});

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    event.pipelines.extend(sheet(PIPELINE, SPRITE));
}

pub fn resources_loaded(host: &dyn ClientHost) {
    *lock(&LOADED) = find(host, PIPELINE);
}

pub fn left_the_world() {
    lock(&KNOWN).clear();
    lock(&ARMS).clear();
}

pub fn client_tick_post(host: &dyn ClientHost) {
    let rows = match host.query(&SEEN) {
        Ok(rows) => rows,
        Err(error) => {
            log::debug!("no magnet is seen: {error:?}");
            return;
        }
    };
    let told = rows.iter().flatten().filter_map(|row| {
        let AttachmentHolder::Entity(magnet) = row.holder else {
            return None;
        };
        let seen = row.value;
        let owner = u32::try_from(seen.owner).ok()?;
        let over = |[x, y, z]: [f64; 3]| [x, y + seen.height, z];
        let load = seen.load.and_then(|load| {
            let load = host.entity(u32::try_from(load).ok()?)?;
            Some(Load {
                id: load.id(),
                top: over(load.position(host)?),
            })
        });
        Some((magnet.id(), owner, over(seen.at), load))
    });
    let told: Vec<_> = told.collect();
    let mut known = lock(&KNOWN);
    let now = told.into_iter().map(|(magnet, owner, top, load)| {
        let last = known.get(&magnet).map(|known| known.shown);
        let shown = last.unwrap_or_else(|| Shown::new(top)).follow(top, load);
        (magnet, Known { owner, shown })
    });
    *known = now.collect();
}

/// Where the line of a player this picture shows from outside begins.
pub fn render_player_pre(host: &dyn ClientHost, event: &RenderPlayerPreEvent<'_>) {
    let player = event.player;
    if event.who.local && host.camera_type() == CameraType::FirstPerson {
        // In his inventory.
        return;
    }
    if !lock(&KNOWN).values().any(|known| known.owner == player.id) {
        return;
    }
    let Some(entity) = host.entity(player.id) else {
        return;
    };
    let Some(feet) = entity.position_at(host, player.partial) else {
        return;
    };
    let size = entity
        .dimensions(host)
        .map_or(1.0, |[width, _]| f64::from(width) / PLAYER);
    let head = player.body_yaw + player.head_yaw;
    let sneaks = entity.is_crouching(host) == Some(true);
    lock(&ARMS).push(Arm {
        player: player.id,
        tip: tip(feet, player.body_yaw, head, sneaks, size),
        light: light(host, feet.map(|c| c + 0.01)).unwrap_or(1.0),
    });
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    // Before water and glass, so that they tint what is behind them.
    if event.stage != RenderLevelStage::AfterOpaqueBlocks {
        return;
    }
    let arms = std::mem::take(&mut *lock(&ARMS));
    let part = event.view.partial_tick;
    let magnets: Vec<(u32, [f64; 3])> = lock(&KNOWN)
        .values()
        .map(|known| (known.owner, known.shown.at(part)))
        .collect();
    if magnets.is_empty() {
        return;
    }
    if let Some(pipeline) = *lock(&LOADED) {
        let faces: Vec<PipelineQuad> = magnets
            .iter()
            .flat_map(|&(_, top)| {
                let light = light(host, top).unwrap_or(1.0);
                MODEL.iter().map(move |&(corners, uv)| {
                    let bright = light * shade(&corners);
                    let corners = corners.map(|corner| placed(corner, top));
                    face(corners, uv, colour([1.0; 3], bright))
                })
            })
            .collect();
        if let Err(error) = event.draw.pipeline_quads(pipeline, &faces) {
            log::debug!("a magnet is not drawn: {error:?}");
        }
    }
    let Some(camera) = host.camera() else {
        return;
    };
    let eye = Eye {
        at: event.view.camera,
        view: camera.view,
        projection: camera.projection,
        window: host.window_size().unwrap_or([1920, 1080]),
    };
    let own = wearer_behind_the_eyes(host).map(|wearer| wearer.id());
    let mut lines = Vec::new();
    for (owner, [x, y, z]) in magnets {
        let (from, to, light) = if own == Some(owner) {
            // His own is as bright at night as his arm.
            let tip = own_tip(eye.at, camera.yaw);
            ([x, y - UNDER_TOP_OWN, z], tip, 1.0)
        } else if let Some(arm) = arms.iter().find(|arm| arm.player == owner) {
            ([x, y - UNDER_TOP, z], arm.tip, arm.light)
        } else {
            continue;
        };
        lines.extend(dashes(from, to, &eye).into_iter().map(|(a, b, is_black)| {
            let colour = colour(if is_black { BLACK } else { YELLOW }, light);
            WorldLine::new(a, b, colour, WIDTH, WorldDepth::Tested)
        }));
    }
    if !lines.is_empty()
        && let Err(error) = event.draw.lines(&lines)
    {
        log::debug!("the crane's line is not drawn: {error:?}");
    }
}

fn colour(of: [f32; 3], bright: f32) -> u32 {
    let [red, green, blue] = of.map(|part| ((part * bright).clamp(0.0, 1.0) * 255.0) as u32);
    0xFF00_0000 | red << 16 | green << 8 | blue
}
