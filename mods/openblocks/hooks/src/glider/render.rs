//! The wing. The game draws no entity type a mod declares, so it is drawn with its player, and over
//! the window's own eyes by itself. Its place is the player's then too, not that of an entity a
//! tick behind.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::glider::entity::Out;
use ox::glider::render::{Seen, between, brightness, corners, sun, turned};

use super::entity::OUT;

const SPRITE: &str = "openblocks:models/hangglider";
const PIPELINE: &str = "openblocks:hang_glider";

/// A player with a glider, as this client saw them in its last tick.
struct Known {
    player: u128,
    entity: u32,
    at: [f64; 3],
    own: bool,
    out: Out,
}

static KNOWN: Mutex<Vec<Known>> = Mutex::new(Vec::new());
static CLOTH: Mutex<Option<RenderPipelineRef>> = Mutex::new(None);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    let (Ok(id), Ok(sprite)) = (Identifier::parse(PIPELINE), Identifier::parse(SPRITE)) else {
        return;
    };
    let (blend, depth) = (PipelineBlend::Translucent, WorldDepth::Tested);
    event.pipelines.push(
        RenderPipeline::new(id.clone(), id, blend, depth)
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
    *lock(&CLOTH) = match found {
        Ok(Ok(pipeline)) => Some(pipeline),
        other => {
            log::warn!("no hang glider over one's own eyes: {other:?}");
            None
        }
    };
}

/// Who has a glider out, asked once a tick.
pub fn client_tick_post(host: &dyn ClientHost) {
    let own = host.local_player();
    let known = match host.query(&OUT) {
        Ok(rows) => rows
            .iter()
            .flatten()
            .filter_map(|row| {
                let AttachmentHolder::Player(player) = row.holder else {
                    return None;
                };
                let at = player.entity().position(host);
                Some(Known {
                    player: player.uuid(),
                    entity: player.entity().id(),
                    at: at.unwrap_or([f64::MAX; 3]),
                    own: own == Some(player),
                    out: *row.value,
                })
            })
            .collect(),
        Err(error) => {
            log::debug!("no hang glider is seen: {error:?}");
            Vec::new()
        }
    };
    *lock(&KNOWN) = known;
}

pub fn left_the_world() {
    lock(&KNOWN).clear();
}

/// A player's glider as this client knows it.
pub fn seen(player: u128) -> Option<Out> {
    let known = lock(&KNOWN);
    Some(known.iter().find(|one| one.player == player)?.out)
}

/// Whether the holder of an item has a glider out. The game names a player only by where
/// they are, but for one's own first person.
pub fn has_out(owner: &ItemModelOwner) -> bool {
    const NEAR: f64 = 1.5;
    if owner.entity_type.to_string() != "minecraft:player" {
        return false;
    }
    lock(&KNOWN).iter().any(|one| {
        if owner.is_local_player {
            return one.own;
        }
        let apart = one.at.iter().zip(owner.position);
        apart.map(|(a, b)| (a - b).abs()).all(|away| away < NEAR)
    })
}

pub fn render_player_post(event: &mut RenderPlayerPostEvent<'_>) {
    let (local, id) = (event.who.local, event.player.id);
    let out = {
        let known = lock(&KNOWN);
        let one = known
            .iter()
            .find(|one| if local { one.own } else { one.entity == id });
        one.map(|one| one.out)
    };
    let Some(out) = out else {
        return;
    };
    let who = if local {
        Seen::OwnOutside
    } else {
        Seen::Others
    };
    if let Some(wing) = corners(who, out.deployed) {
        // The game's own frame here has the player's front at z.
        event.draw.push();
        event.draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
        // Seen from below too: the game draws both sides.
        event
            .draw
            .quad(SPRITE, wing, [0.0, 0.0, 16.0, 16.0], 0x00FF_FFFF);
        event.draw.pop();
    }
}

/// Over one's own eyes: there is no player to draw it with.
pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterOpaqueBlocks
        || host.camera_type() != CameraType::FirstPerson
    {
        return;
    }
    let deployed = lock(&KNOWN)
        .iter()
        .find(|one| one.own)
        .map(|one| one.out.deployed);
    let (Some(deployed), Some(pipeline)) = (deployed, *lock(&CLOTH)) else {
        return;
    };
    let (Some(wing), Some([now, before])) = (corners(Seen::Own, deployed), host.local_body_yaw())
    else {
        return;
    };
    let eyes = event.view.camera;
    let yaw = between(before, now, event.view.partial_tick);
    let light = (light(host, eyes).unwrap_or(1.0) * 255.0) as u32;
    let colour = 0xFF00_0000 | light << 16 | light << 8 | light;
    let quad = PipelineQuad::spanning(turned(wing, yaw, eyes), colour);
    if let Err(error) = event.draw.pipeline_quads(pipeline, &[quad]) {
        log::debug!("the hang glider is not drawn: {error:?}");
    }
}

/// How bright it is at a place, 0 to 1.
pub fn light(host: &dyn ClientHost, eyes: [f64; 3]) -> Option<f32> {
    let level = host.local_player()?.entity().level(host)?;
    let at = eyes.map(|c| c.floor() as i32);
    let block = level.brightness(host, LightLayer::Block, at)?;
    let sky = level.brightness(host, LightLayer::Sky, at)?;
    Some(brightness(block, sky, sun(level.day_time(host)?)))
}
