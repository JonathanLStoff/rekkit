//! The scaffolding in the world: its ticks take it down. Its fuel value is in its block file.

use mod_api::*;
use ox::base::config::settings;
use ox::simple::scaffolding::decays;

use super::later::{self, Job};

const SCAFFOLDING: &str = "openblocks:scaffolding";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let scaffolding = r.block_key(SCAFFOLDING);
    r.block_part(scaffolding, Scaffolding);
}

struct Scaffolding;

#[mod_api::horizon_part]
impl BlockPart for Scaffolding {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        tick(level, &event.dimension, event.pos);
        Flow::Cancel
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        tick(level, &event.dimension, event.pos);
        Flow::Cancel
    }
}

fn tick(level: &mut dyn LevelWriteHost, dimension: &LevelDimension, pos: BlockPos) {
    let pos = [pos.x, pos.y, pos.z];
    let decays = decays(settings().scaffolding.despawn_rate, |rate| {
        let drawn = level.with_random(|random| random.next_int_bound(rate));
        drawn.and_then(Result::ok).unwrap_or(rate)
    });
    if decays && level.remove_block(pos, false) {
        later::note(dimension, pos, Job::Drop(SCAFFOLDING));
    }
}
