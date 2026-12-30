//! The sleeping bag on whoever wears it, standing or asleep. The game does not ask a worn item for
//! a model of its own, so the bag is a layer over the player.

use std::sync::Arc;

use mod_api::*;
use ox::sleep::sleeping_bag_render::{BAG, Cube, LIFT, PILLOW, SPRITE, TEXTURE, on_pillow};
use rekkit_hooks::model_box::ModelBox;

use super::sleeping_bag::worn;

const PLAYER: &str = "minecraft:player";
/// On a player's picture: 1 with a bag, 2 with an enchanted one.
const WORN: &str = "openblocks:sleeping_bag";

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn register_entity_render_state_modifiers(
    event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
) {
    event.modifiers.register(PLAYER.into(), Arc::new(Told));
}

/// Tells the layer who wears a bag: a layer sees nothing of the world.
struct Told;

impl EntityRenderStateModifier for Told {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        if let Some(bag) = worn(host, entity) {
            let enchanted = !bag.enchantments().is_empty();
            values.set(WORN, Tag::Byte(if enchanted { 2 } else { 1 }));
        }
        Ok(())
    }
}

pub fn register_entity_layers(event: &mut RegisterEntityLayersEvent<'_>) {
    let layer = Arc::new(Bag);
    for model in [PlayerModel::Wide, PlayerModel::Slim] {
        if let Err(error) = event.layers.add(LayerTarget::Player(model), layer.clone()) {
            log::error!("nobody sees a worn sleeping bag: {error}");
        }
    }
}

struct Bag;

fn quads((at, size, offset): Cube) -> [rekkit_hooks::model_box::Quad; 6] {
    let mut cube = ModelBox::new(at, size, offset);
    cube.texture = TEXTURE;
    cube.quads()
}

impl EntityRenderLayer for Bag {
    fn submit(
        &self,
        entity: &EntityRenderState,
        _: Option<&PosedParts>,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(&Tag::Byte(worn)) = entity.values.get(WORN) else {
            return Ok(());
        };
        if !draw.model_frame() {
            return Err("no model to put a sleeping bag on".into());
        }
        draw.set_glint(worn == 2);
        let pillow = quads(PILLOW).map(|(corners, uv)| (corners.map(on_pillow), uv));
        for (corners, uv) in quads(BAG).into_iter().chain(pillow) {
            if !draw.quad(SPRITE, corners, uv, 0x00FF_FFFF) {
                return Err(format!("no texture {SPRITE}"));
            }
        }
        draw.set_glint(false);
        Ok(())
    }
}

/// Lifts a sleeper onto the ground they lie on.
pub fn set_player_pose(host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
    let body = event.player_ref.entity();
    let sleeps = host.living(body).and_then(|it| it.is_sleeping(host));
    if sleeps != Some(true) || worn(host, body).is_none() {
        return;
    }
    let mut root = PartPose::ZERO;
    root.z = -LIFT;
    if let Err(error) = event.pose.set_root(root) {
        log::debug!("a sleeper lies in the ground: {error:?}");
    }
}
