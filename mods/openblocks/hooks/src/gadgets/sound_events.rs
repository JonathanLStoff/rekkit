//! What the worn sonic glasses show: the darkened world and an icon at each sound.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::gadgets::sound_events::{Dim, Heard, MOST, ahead, dim, facing, icon, is_near, sprites};

/// Worn as a helmet; how they look then is data: the item's file and its model for the head.
pub const SONIC_GLASSES: &str = "openblocks:sonicglasses";

const OBSIDIAN: &str = "openblocks:item/glasses_obsidian";
const SPRITE_SHADER: &str = "openblocks:sprite";
const OBSIDIAN_SHADER: &str = "openblocks:glasses_obsidian";
/// How far ahead the darkness hangs, and half its width: past the edges of any view.
const DARKNESS: (f64, f64) = (0.5, 20.0);

/// The sounds are heard where there is no game to ask who wears the glasses.
static WORN: AtomicBool = AtomicBool::new(false);
/// The eyes of the last picture, for the same reason.
static EYE: Mutex<Option<[f64; 3]>> = Mutex::new(None);
static HEARD: Mutex<Vec<Heard>> = Mutex::new(Vec::new());
/// By the picture they draw.
static PIPELINES: LazyLock<Mutex<HashMap<&'static str, RenderPipelineRef>>> =
    LazyLock::new(Mutex::default);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// One pipeline for each picture: a pipeline has only one.
fn pipelines() -> impl Iterator<Item = (&'static str, &'static str)> {
    let icons = sprites().map(|sprite| (sprite, SPRITE_SHADER));
    icons.chain([(OBSIDIAN, OBSIDIAN_SHADER)])
}

fn pipeline_id(sprite: &str) -> Option<Identifier> {
    Identifier::parse(&format!("openblocks:heard/{}", sprite.replace(':', "/"))).ok()
}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for (sprite, shader) in pipelines() {
        let (Some(id), Ok(shader), Ok(sprite)) = (
            pipeline_id(sprite),
            Identifier::parse(shader),
            Identifier::parse(sprite),
        ) else {
            continue;
        };
        let (blend, depth) = (PipelineBlend::Translucent, WorldDepth::ThroughWalls);
        // Optional: a resource pack without one of the pictures must not stop the game.
        let pipeline = RenderPipeline::new(id, shader, blend, depth)
            .textured(PipelineTexture::Sprite(sprite))
            .optional();
        event.pipelines.push(pipeline);
    }
}

/// At the start and after each reload, which makes the old ones useless.
pub fn resources_loaded(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let mut found = lock(&PIPELINES);
    found.clear();
    for (sprite, _) in pipelines() {
        match pipeline_id(sprite).map(|id| assets.render_pipeline(&id)) {
            Some(Ok(pipeline)) => {
                found.insert(sprite, pipeline);
            }
            other => log::warn!("the sonic glasses cannot draw {sprite}: {other:?}"),
        }
    }
}

pub fn play_sound(event: &PlaySoundEvent<'_>) {
    if !WORN.load(Ordering::Relaxed) {
        return;
    }
    let Some(sound) = event.sound.as_ref() else {
        return;
    };
    let mut heard = lock(&HEARD);
    if let Some(known) = heard.iter_mut().find(|one| one.instance == event.instance) {
        known.plays_on(sound.position);
    } else if event.starting {
        // One without a place in the world is as near as can be.
        let eye = lock(&EYE).filter(|_| !sound.relative);
        if eye.is_some_and(|eye| !is_near(sound.position, eye)) {
            return;
        }
        if heard.len() >= MOST {
            heard.remove(0);
        }
        let icon = icon(&sound.identifier);
        let (at, volume, pitch) = (sound.position, sound.volume, sound.pitch);
        heard.push(Heard::new(event.instance, icon, at, volume, pitch));
    }
}

/// Whether the one whose eyes this window looks through wears the glasses.
fn worn(host: &dyn ClientHost) -> Option<bool> {
    let equipment = host
        .client_living_snapshot(host.camera_entity()?)?
        .equipment?;
    let helmet = equipment[EquipmentSlot::Head as usize].as_ref()?;
    Some(helmet.item().id(host) == SONIC_GLASSES)
}

pub fn client_tick_post(host: &dyn ClientHost) {
    WORN.store(worn(host) == Some(true), Ordering::Relaxed);
    lock(&HEARD).retain_mut(Heard::tick);
}

pub fn left_the_world() {
    WORN.store(false, Ordering::Relaxed);
    *lock(&EYE) = None;
    lock(&HEARD).clear();
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterLevel {
        return;
    }
    *lock(&EYE) = Some(event.view.camera);
    if WORN.load(Ordering::Relaxed)
        && host.camera_type() == CameraType::FirstPerson
        && let Some(camera) = host.camera()
    {
        let look = [camera.yaw, camera.pitch].map(f64::from);
        if let Err(error) = draw(event, look) {
            log::debug!("the sonic glasses draw nothing: {error:?}");
        }
    }
}

fn draw(event: &mut RenderLevelStageEvent<'_>, [yaw, pitch]: [f64; 2]) -> Result<(), String> {
    let pipelines = lock(&PIPELINES);
    let eye = event.view.camera;
    let forward = ahead(yaw, pitch);
    let hangs = std::array::from_fn(|i| eye[i] + forward[i] * DARKNESS.0);
    let darkness = facing(hangs, DARKNESS.1, yaw, pitch);
    let glasses = &settings().glasses;
    match dim(glasses.opacity, glasses.use_texture) {
        Dim::Not => {}
        Dim::Flat(color) => {
            let quad = WorldQuad::new(darkness, color, WorldDepth::ThroughWalls);
            event.draw.quads(&[quad]).map_err(|e| format!("{e:?}"))?;
        }
        Dim::Picture(opacity) => {
            if let Some(&pipeline) = pipelines.get(OBSIDIAN) {
                let quad = PipelineQuad::spanning(darkness, argb(opacity, 0xff_ffff));
                let drawn = event.draw.pipeline_quads(pipeline, &[quad]);
                drawn.map_err(|e| format!("{e:?}"))?;
            }
        }
    }

    let partial = f64::from(event.view.partial_tick);
    let mut heard = lock(&HEARD).clone();
    let far = |one: &Heard| -> f64 { (0..3).map(|i| (one.at[i] - eye[i]).powi(2)).sum() };
    heard.sort_by(|a, b| far(b).total_cmp(&far(a)));
    for one in &heard {
        for layer in &one.icon {
            let Some(&pipeline) = pipelines.get(layer.sprite) else {
                continue;
            };
            let corners = facing(one.at, one.size * layer.scale, yaw, pitch);
            let quad = PipelineQuad::spanning(corners, argb(one.alpha(partial), layer.color));
            let drawn = event.draw.pipeline_quads(pipeline, &[quad]);
            drawn.map_err(|e| format!("{e:?}"))?;
        }
    }
    Ok(())
}

fn argb(alpha: f64, color: u32) -> u32 {
    ((alpha * 255.0) as u32) << 24 | color
}
