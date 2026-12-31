//! The path in the world: where it may lie, and that it goes with the ground under it.

use mod_api::*;
use ox::simple::path::{lies, may_lie};

use crate::base::carries::carries;

const PATH: &str = "openblocks:path";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let path = r.block_key(PATH);
    let air = r.block_key("minecraft:air");
    r.block_part(path, Path { air });
}

struct Path {
    air: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Path {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        Some(may_lie(ground(level, event.pos)))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Down || lies(ground(level, event.pos)) {
            return None;
        }
        BlockState::of(&level.block_states(), self.air, &[]).ok()
    }
}

fn ground(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
    let below = [x, y - 1, z];
    level.block_state(below)?;
    Some(carries(level, below, BlockFace::Up))
}
