//! The block breaker in the world: it breaks the block before it as a player with a diamond
//! pickaxe, and puts what falls into the inventory behind it.

use mod_api::*;
use ox::world::blockbreaker::{LIT, can_break, count_down, pitch};
use ox::world::six_ways::beside;
use rekkit_hooks::game::{Game, face};

use super::acts::{self, Act};

const BREAKER: &str = "openblocks:blockbreaker";
const ACTIVE: &str = "active";
/// Saved, where the original forgets it: the glow goes on after a reload.
const TIMER: &str = "redstoneAnimTimer";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("blockbreaker")
        .blocks(&["blockbreaker"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Breaker) {
        log::error!("{BREAKER}: {error:?}");
    }
}

/// Its one slot refuses everything in the original, so here it has none.
struct Breaker;

#[mod_api::horizon_part]
impl BlockPart for Breaker {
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
        acts::neighbour_changed(level, event, Act::Break);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Breaker {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(Tag::Int(left)) = event.entity.nbt.get(&TIMER.into()).cloned() else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        if let Some(left) = count_down(left) {
            event.entity.nbt.insert(TIMER.into(), Tag::Int(left));
            return;
        }
        event.entity.nbt.remove(&TIMER.into());
        if let Some(mut game) = Game::new(host) {
            glow(&mut game, event.pos, false);
        }
    }
}

/// Seen by the clients alone: a neighbour told of it would tell the breaker back.
fn glow(game: &mut Game, pos: [i32; 3], active: bool) -> Option<()> {
    let state = game.level.block_state(&*game.host, pos)?;
    let states = game.host.block_states();
    let lit = state
        .with(&states, ACTIVE, if active { "true" } else { "false" })
        .ok()?;
    if lit != state {
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
        let _ = game.level.set_block(game.host, pos, lit, flags);
    }
    None
}

pub fn act(game: &mut Game, pos: [i32; 3]) -> Option<()> {
    if !game.is_loaded(pos) || game.native_block(pos) != BREAKER {
        return None;
    }
    game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(TIMER.into(), Tag::Int(LIT));
    });
    glow(game, pos, true);
    let random = game
        .level
        .with_random(game.host, |random| random.next_float())
        .unwrap_or(0.5);
    let middle = pos.map(|at| f64::from(at) + 0.5);
    // Also when there is nothing to break.
    game.play_sound(
        "minecraft:block.piston.contract",
        middle,
        0.5,
        pitch(random),
    );

    let facing = acts::facing(game, pos)?;
    let target = beside(pos, facing, 1);
    if !game.is_loaded(target) {
        return None;
    }
    let level = game.level;
    let state = level.block_state(&*game.host, target)?;
    let block = game.native_block(target);
    let hardness = game.host.block_states().destroy_speed(state);
    if !can_break(&block, hardness) {
        return None;
    }
    let before = items_in(game, target);
    let pickaxe = ItemStack::of(game.key("minecraft:diamond_pickaxe")?);
    let eye = target.map(|at| f64::from(at) + 0.5);
    let action = PlayerAction::BreakBlock { pos: target };
    acts::as_player(game, action, pickaxe, eye, [0.0, 0.0])?;
    // The game leaves a liquid where it broke one; the original clears its cell.
    let liquid = ["minecraft:water", "minecraft:lava"].contains(&block.as_str());
    if liquid && level.block_state(&*game.host, target) == Some(state) {
        game.set_block(target, "minecraft:air");
    }
    // The side is the one the original names, the inventory's far one: a furnace over a breaker
    // takes ore, not fuel.
    let behind = beside(pos, facing.opposite(), 1);
    let items = level.capability(game.host, &ITEMS, behind, Some(face(facing.opposite())))?;
    for drop in items_in(game, target) {
        if before.contains(&drop) {
            continue;
        }
        let Some(item) = game.host.item_entity(drop) else {
            continue;
        };
        let Some(mut stack) = item.stack(&*game.host) else {
            continue;
        };
        let resource = ItemResource::of(&stack);
        let mut left = stack.count();
        let put = game.host.transaction(|host, tx| {
            for slot in 0..items.size(host) {
                if left > 0 {
                    left -= items.insert(host, tx, slot, &resource, left).min(left);
                }
            }
            Ok::<_, ()>(())
        });
        if put.is_err() || left == stack.count() {
            continue;
        }
        if left == 0 {
            drop.discard(game.host);
        } else if stack.set_count(left).is_err() || item.set_stack(game.host, stack).is_err() {
            log::error!("{BREAKER}: a drop kept its size");
            drop.discard(game.host);
        }
    }
    None
}

/// The items that touch the cell (`DropCapture`): what a broken chest held is among them.
fn items_in(game: &Game, pos: [i32; 3]) -> Vec<EntityRef> {
    let (low, high) = (pos.map(f64::from), pos.map(|at| f64::from(at) + 1.0));
    let found = game.level.entities_in(&*game.host, low, high);
    let mut found = found.unwrap_or_default();
    found.retain(|&entity| game.host.item_entity(entity).is_some());
    found
}
