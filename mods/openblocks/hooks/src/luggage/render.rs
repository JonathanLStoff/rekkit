//! The luggage's looks: the mob, the charge over a special one, and the bag as an item.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::luggage::model::{cubes, lifted};
use ox::luggage::render::{CHARGE, CHARGE_COLOUR, PLAIN, SPECIAL, charge_offset, item_tint, tint};

use super::item::{LUGGAGE, is_special};
use super::mob::{KIND, LOOK};

const PIPELINE: &str = "openblocks:luggage_charge";
const SHADER: &str = "openblocks:sprite";
const IS_SPECIAL: &str = "openblocks:special";
const IS_OWNED: &str = "openblocks:owned";

/// The charges of this picture, in the world. The mob's own drawing cannot add light.
static CHARGES: Mutex<Vec<PipelineQuad>> = Mutex::new(Vec::new());
static GLOW: Mutex<Option<RenderPipelineRef>> = Mutex::new(None);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---- the mob ---------------------------------------------------------------

pub fn register_entity_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(KIND.into(), Arc::new(Mob));
}

pub fn register_entity_render_state_modifiers(
    event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
) {
    event.modifiers.register(KIND.into(), Arc::new(Told));
}

/// Hands the renderer what the server told of each one.
struct Told;

impl EntityRenderStateModifier for Told {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let told = host.query(&LOOK).map_err(|error| format!("{error:?}"))?;
        // One the server has told nothing of yet is a plain one.
        let look = told.get(AttachmentHolder::Entity(entity));
        let look = look.ok().flatten().unwrap_or_default();
        values.set(IS_SPECIAL, Tag::Byte(look.special.into()));
        values.set(IS_OWNED, Tag::Byte(look.owner.is_some().into()));
        Ok(())
    }
}

struct Mob;

impl EntityRenderer for Mob {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(living) = &entity.living else {
            return Err(format!("{KIND} is not drawn as a living entity"));
        };
        let is = |key: &str| entity.values.get(key) == Some(&Tag::Byte(1));
        let special = is(IS_SPECIAL);
        let sprite = if special { SPECIAL } else { PLAIN };
        let colour = tint(special, entity.age);
        let cubes = cubes(living.walk_animation_pos, living.walk_animation_speed);
        let faces: Vec<_> = cubes.iter().flat_map(|cube| cube.faces()).collect();
        if special
            && is(IS_OWNED)
            && let Some(transform) = draw.entity_transform()
        {
            let feet = transform.position_at(entity.partial);
            let moved = charge_offset(entity.age);
            let (sin, cos) = f64::from(living.body_rot).to_radians().sin_cos();
            lock(&CHARGES).extend(faces.iter().map(|(corners, uv)| {
                let corners = lifted(*corners).map(|corner| {
                    let [x, y, z] = corner.map(f64::from);
                    [
                        feet[0] + x * cos - z * sin,
                        feet[1] + y,
                        feet[2] + z * cos + x * sin,
                    ]
                });
                let uv = uv.map(|at| at.map(|c| c + moved));
                PipelineQuad::new(corners, uv, CHARGE_COLOUR)
            }));
        }
        draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        for (corners, uv) in faces {
            let ([left, top], [right, bottom]) = (uv[0], uv[2]);
            let part = [left, top, right, bottom].map(|edge| edge * 16.0);
            if !draw.quad(sprite, corners, part, colour) {
                return Err(format!("no texture {sprite}"));
            }
        }
        Ok(())
    }
}

// ---- the charge ------------------------------------------------------------

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    let ids = [PIPELINE, SHADER, CHARGE].map(Identifier::parse);
    if let [Ok(id), Ok(shader), Ok(sprite)] = ids {
        let (blend, depth) = (PipelineBlend::Additive, WorldDepth::Tested);
        let pipeline = RenderPipeline::new(id, shader, blend, depth);
        event
            .pipelines
            .push(pipeline.textured(PipelineTexture::Sprite(sprite)));
    }
}

/// At the start and after each reload, which makes the old one useless.
pub fn resources_loaded(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let found = Identifier::parse(PIPELINE).map(|id| assets.render_pipeline(&id));
    *lock(&GLOW) = match found {
        Ok(Ok(pipeline)) => Some(pipeline),
        other => {
            log::warn!("a special luggage has no charge: {other:?}");
            None
        }
    };
}

pub fn render_level_stage(event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterTranslucentBlocks {
        return;
    }
    let charges = std::mem::take(&mut *lock(&CHARGES));
    let Some(pipeline) = lock(&GLOW).filter(|_| !charges.is_empty()) else {
        return;
    };
    if let Err(error) = event.draw.pipeline_quads(pipeline, &charges) {
        log::debug!("a luggage's charge is not drawn: {error:?}");
    }
}

pub fn left_the_world() {
    lock(&CHARGES).clear();
}

// ---- the item --------------------------------------------------------------

pub fn register_special_model_renderer(event: &mut RegisterSpecialModelRendererEvent<'_>) {
    event.renderers.register(LUGGAGE.to_owned(), Arc::new(Bag));
}

/// The bag in a slot, a hand and on the ground: the size its data gives decides the look.
struct Bag;

impl SpecialModelRenderer for Bag {
    fn extract(
        &self,
        _: &dyn ClientHost,
        stack: &ItemStack,
        _: &Tag,
    ) -> Result<Vec<SpecialModelPart>, String> {
        let special = is_special(stack);
        let model = if special {
            "openblocks:item/luggage_special"
        } else {
            "openblocks:item/luggage"
        };
        let colour = 0xFF00_0000 | item_tint(special);
        Ok(vec![SpecialModelPart::new(model).with_tints(vec![colour])])
    }
}
