//! The crane on the back of whoever wears it, and its arm over one's own eyes.
//!
//! The game does not ask a worn item for a model of its own, so it is a layer over its wearer.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::crane::backpack::ITEM;
use ox::crane::draw_backpack::{
    ARM, BACKPACK, Cube, SPRITE, TEXTURE, TOWER, before_the_eyes, grown, pivot,
};
use rekkit_hooks::model_box::{ModelBox, Quad};

const PLAYER: &str = "minecraft:player";
/// Those besides players that wear what they are given or find.
pub const OTHERS: [&str; 12] = [
    "minecraft:armor_stand",
    "minecraft:zombie",
    "minecraft:zombie_villager",
    "minecraft:husk",
    "minecraft:drowned",
    "minecraft:skeleton",
    "minecraft:stray",
    "minecraft:bogged",
    "minecraft:wither_skeleton",
    "minecraft:zombified_piglin",
    "minecraft:piglin",
    "minecraft:piglin_brute",
];
/// On the picture of one who wears it: 1, or 2 for an enchanted one.
const WORN: &str = "openblocks:crane";
const PIPELINE: &str = "openblocks:crane_arm";
/// Solid where the picture is, and nothing where it is clear.
const SHADER: &str = "openblocks:hang_glider";
const WHITE: u32 = 0xFFFF_FFFF;

static LOADED: Mutex<Option<RenderPipelineRef>> = Mutex::new(None);

fn loaded() -> MutexGuard<'static, Option<RenderPipelineRef>> {
    LOADED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The crane this window sees on `body`.
fn worn(host: &dyn ClientHost, body: EntityRef) -> Option<ItemStack> {
    let equipment = host.client_living_snapshot(body)?.equipment?;
    let chest = equipment[EquipmentSlot::Chest as usize].as_ref()?;
    (chest.item().id(host) == ITEM).then(|| chest.clone())
}

// ---- on a back -------------------------------------------------------------

pub fn register_entity_render_state_modifiers(
    event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
) {
    let told = Arc::new(Told);
    for kind in OTHERS.into_iter().chain([PLAYER]) {
        event.modifiers.register(kind.into(), told.clone());
    }
}

/// Tells the layer who wears a crane: a layer sees nothing of the world.
struct Told;

impl EntityRenderStateModifier for Told {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        if let Some(crane) = worn(host, entity) {
            let enchanted = !crane.enchantments().is_empty();
            values.set(WORN, Tag::Byte(if enchanted { 2 } else { 1 }));
        }
        Ok(())
    }
}

pub fn register_entity_layers(event: &mut RegisterEntityLayersEvent<'_>) {
    let layer = Arc::new(Crane);
    let players = [PlayerModel::Wide, PlayerModel::Slim].map(LayerTarget::Player);
    let others = OTHERS.map(|kind| LayerTarget::Entity(kind.into()));
    for target in players.into_iter().chain(others) {
        if let Err(error) = event.layers.add(target.clone(), layer.clone()) {
            log::error!("nobody sees a crane on {target:?}: {error}");
        }
    }
}

struct Crane;

fn quads((at, size, offset): Cube) -> [Quad; 6] {
    let shape = ModelBox {
        texture: TEXTURE,
        ..ModelBox::new(at, size, offset)
    };
    shape.quads()
}

impl EntityRenderLayer for Crane {
    fn submit(
        &self,
        entity: &EntityRenderState,
        parts: Option<&PosedParts>,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(&Tag::Byte(worn)) = entity.values.get(WORN) else {
            return Ok(());
        };
        if !draw.model_frame() {
            return Err("no model to put a crane on".into());
        }
        let pose = |part| {
            let posed = parts.and_then(|parts| parts.get(part));
            posed.map_or(PartPose::ZERO, |posed| posed.pose)
        };
        let (body, head) = (pose(HumanoidPart::Body), pose(HumanoidPart::Head));
        let living = entity.living.as_ref();
        let sneaks = living.is_some_and(|living| living.pose == Pose::Crouching);
        draw.set_glint(worn == 2);

        draw.push();
        draw.translate([body.x, body.y, body.z].map(|pixels| pixels / 16.0));
        for (axis, turn) in [
            ([0.0, 0.0, 1.0], body.z_rot),
            ([0.0, 1.0, 0.0], body.y_rot),
            ([1.0, 0.0, 0.0], body.x_rot),
        ] {
            if turn != 0.0 {
                draw.rotate_about(axis, turn.to_degrees(), [0.0; 3]);
            }
        }
        let back = quads(BACKPACK).map(|(corners, uv)| (corners.map(grown), uv));
        let is_drawn = put(draw, back.into_iter().chain(quads(TOWER)));
        draw.pop();

        // The arm is on no part: it stands on the tower and turns as the head does. Today's body
        // is lower when it sneaks.
        draw.push();
        let [x, y, z] = pivot(sneaks);
        draw.translate([x, y + body.y, z].map(|pixels| pixels / 16.0));
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 + head.y_rot.to_degrees(), [0.0; 3]);
        let is_drawn = put(draw, quads(ARM).into_iter()) && is_drawn;
        draw.pop();

        draw.set_glint(false);
        if is_drawn {
            Ok(())
        } else {
            Err(format!("no texture {SPRITE}"))
        }
    }
}

fn put(draw: &mut dyn BlockEntityDrawContext, mut faces: impl Iterator<Item = Quad>) -> bool {
    faces.all(|(corners, uv)| draw.quad(SPRITE, corners, uv, 0x00FF_FFFF))
}

// ---- over one's own eyes ---------------------------------------------------

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    event.pipelines.extend(sheet(PIPELINE, SPRITE));
}

/// A pipeline that draws solid faces with the picture `sprite`.
pub fn sheet(id: &str, sprite: &str) -> Option<RenderPipeline> {
    let [Ok(id), Ok(sprite), Ok(shader)] = [id, sprite, SHADER].map(Identifier::parse) else {
        return None;
    };
    let (blend, depth) = (PipelineBlend::Translucent, WorldDepth::Tested);
    let pipeline = RenderPipeline::new(id, shader, blend, depth)
        .textured(PipelineTexture::Sprite(sprite))
        .writes_depth()
        // A pack that breaks the picture must not stop the game.
        .optional();
    Some(pipeline)
}

/// Asked at the start and after each reload, which makes the old one useless.
pub fn find(host: &dyn ClientHost, id: &str) -> Option<RenderPipelineRef> {
    let assets = host.render_assets();
    match Identifier::parse(id).map(|id| assets.render_pipeline(&id)) {
        Ok(Ok(pipeline)) => Some(pipeline),
        other => {
            log::warn!("{id} is not seen: {other:?}");
            None
        }
    }
}

/// A face with its part of the picture, in sixteenths, times `colour`.
pub fn face(corners: [[f64; 3]; 4], uv: [f32; 4], colour: u32) -> PipelineQuad {
    let [left, top, right, bottom] = uv.map(|edge| edge / 16.0);
    PipelineQuad::new(
        corners,
        [[left, top], [left, bottom], [right, bottom], [right, top]],
        colour,
    )
}

pub fn resources_loaded(host: &dyn ClientHost) {
    *loaded() = find(host, PIPELINE);
}

/// Whoever this window looks out of, when he wears a crane.
pub fn wearer_behind_the_eyes(host: &dyn ClientHost) -> Option<EntityRef> {
    if host.camera_type() != CameraType::FirstPerson {
        return None;
    }
    let eyes = host.camera_entity()?;
    worn(host, eyes).map(|_| eyes)
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterOpaqueBlocks || wearer_behind_the_eyes(host).is_none()
    {
        return;
    }
    let (Some(pipeline), Some(camera)) = (*loaded(), host.camera()) else {
        return;
    };
    let eyes = event.view.camera;
    let arm = quads(ARM).map(|(corners, uv)| {
        let corners = corners.map(|corner| before_the_eyes(corner, eyes, camera.yaw));
        // No light is asked for, as in the original: it is as bright at night.
        face(corners, uv, WHITE)
    });
    if let Err(error) = event.draw.pipeline_quads(pipeline, &arm) {
        log::debug!("the crane's arm is not drawn: {error:?}");
    }
}
