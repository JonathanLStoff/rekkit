//! The block placer in the world: when a signal comes, a stand-in uses its first item on the cell
//! before it.

use mod_api::*;
use ox::world::block_placer::use_of;
use rekkit_hooks::game::Game;

use super::acts::{self, Act};
use crate::simple::ropeladder::{ROPE, hang};

pub const PLACER: &str = "openblocks:block_placer";
const SNOW: &str = "minecraft:snow";
const LAYERS: &str = "layers";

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
    // Eight layers are a whole block, which nothing replaced.
    if snow_layers(game, used.target).as_deref() == Some("8") {
        return None;
    }
    let (slot, stack) = acts::first_stack(game, pos)?;
    let layers = snow_layers(game, used.target);
    let is_snow = stack.item().id(&*game.host) == SNOW;
    let action = PlayerAction::UseOn {
        hand: Hand::Main,
        pos: used.target,
        // More snow goes onto snow by a click on its top only; the original asks for no side.
        hit: BlockHit::new(
            used.point,
            if layers.is_some() && is_snow {
                [0, 1, 0]
            } else {
                used.face
            },
            false,
        ),
    };
    // Out of the slot while it is used: whatever the use does to the placer, no item is there
    // twice.
    if !game.set_item_slot(pos, slot, None) {
        return None;
    }
    // Today only a single layer of snow gives way to a block, then every one below eight did.
    let deep = layers.filter(|layers| layers != "1" && !is_snow);
    if deep.is_some() {
        game.native_set_block_property(used.target, LAYERS, "1");
    }
    let look = [used.yaw, used.pitch];
    let (mut held, other) = match acts::as_player(game, action, stack.clone(), used.eye, look) {
        Some(done) => (done.held, done.other),
        None => (Some(stack), Vec::new()),
    };
    if let Some(layers) = deep
        && snow_layers(game, used.target).is_some()
    {
        game.native_set_block_property(used.target, LAYERS, &layers);
    }
    if game.native_block(used.target) == ROPE
        && let Some(state) = game.level.block_state(&*game.host, used.target)
        && let Some(mut rest) = held.take_if(|held| held.item().id(&*game.host) == ROPE)
    {
        let used = hang(game, used.target, state, rest.count() + 1, None);
        let left = rest.count().saturating_sub(used);
        // A stack takes no count of 0.
        held = (left > 0 && rest.set_count(left).is_ok()).then_some(rest);
    }
    let lost = match held {
        Some(held) if !game.set_item_slot(pos, slot, Some(held.clone())) => Some(held),
        _ => None,
    };
    for stack in lost.into_iter().chain(other) {
        let _ = game.level.pop_resource(game.host, pos, stack);
    }
    None
}

/// How many layers of snow lie at `pos`; None where there is no snow.
fn snow_layers(game: &Game, pos: [i32; 3]) -> Option<String> {
    (game.native_block(pos) == SNOW)
        .then(|| game.native_block_property(pos, LAYERS))
        .flatten()
}
