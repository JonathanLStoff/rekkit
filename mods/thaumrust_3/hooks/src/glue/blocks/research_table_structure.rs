//! The table's turn when placed, and the research table's shape: scribing tools make it of two tables, and a half
//! turns back into a table when the other goes.
//!
//! The research table's block entity belongs to `research_table`. It asks [`holder`] which half has the contents,
//! and calls [`throw_out`] when a half is removed.

use std::sync::OnceLock;

use mod_api::*;
use tc::research_table::structure::{
    Cell, FACING, HALF, Half, RESEARCH_TABLE, SCRIBING_TOOLS, TABLE, WORN, lies, pair, stands,
};

static TOOLS: OnceLock<ItemKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let table = r.block_key(TABLE);
    r.block_part(table, Table);
    let formed = r.block_key(RESEARCH_TABLE);
    r.block_part(formed, Formed);
    let tools = r.item_key(SCRIBING_TOOLS);
    let _ = TOOLS.set(tools);
    r.item_part(tools, OnTable);
}

/// The half of a research table that stands at `pos`.
fn half(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Half> {
    if level.block(host, pos)?.id(host) != RESEARCH_TABLE {
        return None;
    }
    let half = level.block_property(host, pos, HALF)?;
    Half::from_names(&half, &level.block_property(host, pos, FACING)?)
}

/// The half with the contents, of the research table that has either half at `pos`.
pub fn holder(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<[i32; 3]> {
    let holder = half(host, level, pos)?.holder(pos);
    half(host, level, holder)?.main.then_some(holder)
}

/// For the block entity's `pre_remove_side_effects`: the half with the contents gives worn scribing tools back,
/// whichever half was broken. Its slots are a container's, which the engine scatters itself.
pub fn throw_out(level: &dyn LevelHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
    if of_state(level, event.state).is_some_and(|half| half.main) {
        event.drops.extend(worn_tools());
    }
}

fn worn_tools() -> Option<ItemStack> {
    let mut tools = ItemStack::new(*TOOLS.get()?, 1)?;
    tools.set_damage(WORN);
    Some(tools)
}

/// The half that a state is, for the hooks that see one level.
fn of_state(level: &dyn LevelHost, state: BlockState) -> Option<Half> {
    if level.state_block(state) != Some(RESEARCH_TABLE) {
        return None;
    }
    Half::from_names(
        level.state_property(state, HALF)?,
        level.state_property(state, FACING)?,
    )
}

fn cell(level: &dyn LevelHost, pos: [i32; 3]) -> Cell {
    // An unloaded place reads as air.
    if !level.is_loaded(pos) {
        return Cell::Unknown;
    }
    let state = level.block_state(pos);
    state
        .and_then(|state| of_state(level, state))
        .map_or(Cell::Other, Cell::Half)
}

fn is_table(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == TABLE)
}

/// `ItemInkwell#onItemUseFirst`. None when nothing was made.
fn make_pair(host: &mut dyn ServerHost, tools: &ItemStack, click: &BlockClick<'_>) -> Option<()> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let main = pair(pos, |at| is_table(host, level, at))?;
    let player = host.player(click.player)?;
    let living = host.living(player.entity())?;
    let halves = [(main.partner_pos(pos), main.partner()), (pos, main)];
    let mut changes = Vec::with_capacity(halves.len());
    for (at, half) in halves {
        let before = level.block_state(host, at)?;
        changes.push((at, before, host.block_state_id(&half.state())?));
    }
    // Without telling the neighbours: a half that hears of a change before both stand turns back.
    let flags = BlockUpdateFlags::CLIENTS;
    for &(at, _, state) in &changes {
        if let Err(error) = level.set_block(host, at, state, flags) {
            log::error!("the half at {at:?} was not made: {error:?}");
            for &(at, before, _) in &changes {
                let _ = level.set_block(host, at, before, flags);
            }
            return None;
        }
    }
    let hand = match click.hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    // A creative player's too, as in the original.
    if let Err(error) = living.set_equipment(host, hand, tools.clone().shrink(1)) {
        log::error!("scribing tools were not used up: {error:?}");
    }
    Some(())
}

/// Scribing tools used on a table.
struct OnTable;

#[mod_api::horizon_part]
impl ItemPart for OnTable {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        make_pair(host, event.stack, event.click).map(|()| InteractionResult::SuccessServer)
    }

    /// Ends the click on the client too, where it makes a pair, so that the off hand is not used after it.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        let level = host.level(host.dimension())?;
        pair(event.pos, |at| is_table(&*host, level, at)).map(|_| InteractionResult::Success)
    }
}

struct Table;

#[mod_api::horizon_part]
impl BlockPart for Table {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = lies(event.context.yaw).name();
        let states = level.block_states();
        Some(event.state.with(&states, FACING, facing).ok())
    }
}

struct Formed;

#[mod_api::horizon_part]
impl BlockPart for Formed {
    /// `BlockTable:73-96`. Becoming a table removes the block entity, which drops the contents.
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        // As it is now: an update before this one may have turned it back already.
        let Cell::Half(half) = cell(level, pos) else {
            return;
        };
        if stands(half, pos, |at| cell(level, at)) {
            return;
        }
        let Some(table) = level.block_state_id(TABLE) else {
            log::error!("{TABLE} has no state");
            return;
        };
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        level.set_block(pos, table, flags);
    }
}
