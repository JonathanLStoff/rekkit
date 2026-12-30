//! The block placer in the world: when a signal comes, a stand-in uses its first item on the cell
//! before it.

use mod_api::*;
use ox::world::block_placer::use_of;
use rekkit_hooks::game::Game;

use super::acts::{self, Act};

pub const PLACER: &str = "openblocks:block_placer";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("block_placer")
        .blocks(&["block_placer"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Placer) {
        log::error!("{PLACER}: {error:?}");
    }
}

struct Placer;

#[mod_api::horizon_part]
impl BlockPart for Placer {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(acts::placed(level, event))
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        acts::neighbour_changed(level, event, Act::Place);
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
impl BlockEntityPart for Placer {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        acts::loaded(&host, event);
    }
}

pub fn act(game: &mut Game, pos: [i32; 3]) -> Option<()> {
    if !game.is_loaded(pos) || game.native_block(pos) != PLACER {
        return None;
    }
    let used = use_of(pos, acts::facing(game, pos)?);
    // The original goes on where the target is not loaded, and loads it.
    if !game.is_loaded(used.target) {
        return None;
    }
    let state = game.level.block_state(&*game.host, used.target)?;
    if game.host.block_states().replaceable(state) != Some(true) {
        return None;
    }
    let (slot, stack) = acts::first_stack(game, pos)?;
    let action = PlayerAction::UseOn {
        hand: Hand::Main,
        pos: used.target,
        hit: BlockHit::new(used.point, used.face, false),
    };
    // Out of the slot while it is used: whatever the use does to the placer, no item is there
    // twice.
    if !game.set_item_slot(pos, slot, None) {
        return None;
    }
    let look = [used.yaw, used.pitch];
    let (held, other) = match acts::as_player(game, action, stack.clone(), used.eye, look) {
        Some(done) => (done.held, done.other),
        None => (Some(stack), Vec::new()),
    };
    let lost = match held {
        Some(held) if !game.set_item_slot(pos, slot, Some(held.clone())) => Some(held),
        _ => None,
    };
    for stack in lost.into_iter().chain(other) {
        let _ = game.level.pop_resource(game.host, pos, stack);
    }
    None
}
