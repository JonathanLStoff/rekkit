//! The item dropper in the world: when a signal comes, its first item falls straight down.

use mod_api::*;
use ox::world::item_dropper::{PICKUP_DELAY, drops_at};
use rekkit_hooks::game::Game;

use super::acts::{self, Act};

pub const DROPPER: &str = "openblocks:item_dropper";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("item_dropper")
        .blocks(&["item_dropper"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Dropper) {
        log::error!("{DROPPER}: {error:?}");
    }
}

struct Dropper;

#[mod_api::horizon_part]
impl BlockPart for Dropper {
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        acts::neighbour_changed(level, event, Act::Drop);
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        acts::no_screen_when_sneaking(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Dropper {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        acts::loaded(&host, event);
    }
}

pub fn act(game: &mut Game, pos: [i32; 3]) -> Option<()> {
    if !game.is_loaded(pos) || game.native_block(pos) != DROPPER {
        return None;
    }
    let (slot, stack) = acts::first_stack(game, pos)?;
    let parts = stack.split(1);
    let one = parts.taken?;
    if !game.set_item_slot(pos, slot, parts.remainder) {
        return None;
    }
    let [x, y, z] = drops_at(pos);
    let still = [0.0; 3];
    let level = game.level;
    let dropped =
        level.spawn_item_with_motion(game.host, x, y, z, one.clone(), still, PICKUP_DELAY);
    if !matches!(dropped, Ok(Some(_))) {
        log::warn!("{DROPPER}: an item did not start at {x} {y} {z}: {dropped:?}");
        let _ = level.pop_resource(game.host, pos, one);
    }
    None
}
