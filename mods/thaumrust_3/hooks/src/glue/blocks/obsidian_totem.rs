//! The obsidian totem in the world: its state follows the totems above and below it.
//!
//! A world generation feature asks no block for its state: it places `Look::state` itself.

use mod_api::*;
use tc::obsidian_totem::{BLOCK, Look};

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Totem);
}

fn is_totem(level: &(impl LevelHost + ?Sized), pos: [i32; 3]) -> bool {
    level
        .block_state(pos)
        .is_some_and(|state| level.state_block(state) == Some(BLOCK))
}

/// The state of a totem at `pos`, from the blocks in the world.
fn state_at(level: &(impl LevelHost + ?Sized), pos: BlockPos) -> Option<BlockState> {
    let BlockPos { x, y, z } = pos;
    let above = is_totem(level, [x, y + 1, z]);
    let below = is_totem(level, [x, y - 1, z]);
    level.block_state_id(&Look::of(above, below, [x, y, z]).state())
}

struct Totem;

#[mod_api::horizon_part]
impl BlockPart for Totem {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        state_at(level, event.context.pos).map(Some)
    }

    /// However it was placed. The game leaves out its own updates when the state changes here, so this write
    /// does them: the totems above and below hear of it.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        if let Some(state) = state_at(level, event.pos)
            && state != event.state
        {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            level.set_block([x, y, z], state, flags);
        }
        Flow::Continue
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if !matches!(event.direction, Direction::Up | Direction::Down) {
            return None;
        }
        state_at(level, event.pos).filter(|state| *state != event.state)
    }
}
