//! The warded glass's own part: pistons, and the frame that follows the warded glass around it. The rest is in
//! [`super::warding`], shared by all warded blocks.

use mod_api::*;
use tc::warded_glass::{BLOCK, SIDES, beside, opposite, state};

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Glass);
}

fn is_glass(level: &(impl LevelHost + ?Sized), state: BlockState) -> bool {
    level.state_block(state) == Some(BLOCK)
}

/// The state of the glass at `pos` by the blocks around it. A side that is not loaded stays as in `old`.
fn state_at(
    level: &(impl LevelHost + ?Sized),
    pos: [i32; 3],
    old: BlockState,
) -> Option<BlockState> {
    let joined = std::array::from_fn(|side| {
        let there = beside(pos, side);
        if level.is_loaded(there) {
            let state = level.block_state(there);
            state.is_some_and(|state| is_glass(level, state))
        } else {
            level.state_property(old, SIDES[side].0) == Some("true")
        }
    });
    level.block_state_id(&state(joined))
}

struct Glass;

#[mod_api::horizon_part]
impl BlockPart for Glass {
    /// Whatever the `allow_warded_stone` option says: the original has a tile entity, which no piston moves.
    fn piston_push_reaction(&self, _: &mut PistonPushReactionEvent) -> Option<PushReaction> {
        Some(PushReaction::Immoveable)
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        state_at(level, [x, y, z], event.state).map(Some)
    }

    /// However it was placed: a glass that is put back is written without telling the glass around it, and what
    /// is around it may have changed meanwhile. The game leaves out its own updates when the state changes here,
    /// so the write of this glass does them.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        if event.old.block() == event.state.block() {
            return Flow::Continue;
        }
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        for side in 0..SIDES.len() {
            let there = beside(pos, side);
            if !level.is_loaded(there) {
                continue;
            }
            let Some(old) = level.block_state(there) else {
                continue;
            };
            if !is_glass(level, old) {
                continue;
            }
            let joined = level.state_with_property(old, SIDES[opposite(side)].0, "true");
            if let Some(joined) = joined.filter(|joined| *joined != old) {
                let quiet = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
                level.set_block(there, joined, quiet);
            }
        }
        if let Some(state) = state_at(level, pos, event.state)
            && state != event.state
        {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            level.set_block(pos, state, flags);
        }
        Flow::Continue
    }

    /// By the event alone: a glass about to be placed is asked before it is in the world.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let side = match event.direction {
            Direction::Down => 0,
            Direction::Up => 1,
            Direction::North => 2,
            Direction::South => 3,
            Direction::West => 4,
            Direction::East => 5,
        };
        let joined = is_glass(level, event.neighbour).to_string();
        level
            .state_with_property(event.state, SIDES[side].0, &joined)
            .filter(|state| *state != event.state)
    }
}
