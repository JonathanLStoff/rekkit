//! Greatwood and silverwood logs and leaves in the world: marking leaves, their decay, fire, drips and the sparkle.

use std::sync::{Mutex, OnceLock};

use super::held::{self, Queue};
use crate::glue::client::particle_light;
use mod_api::*;
use tc::magical_trees::{
    Cell, DRIP_ODDS, FIRE_ODDS, GREATWOOD_LEAVES, GREATWOOD_LOG, LEAF_REACH, LOG_REACH,
    SILVERWOOD_LEAVES, SILVERWOOD_LOG, SPARKLE_ODDS, Tick, around, corners, drip_at, marks,
    sparkle_at, tick,
};

const LOGS: &str = "minecraft:logs";
const LEAVES: &str = "minecraft:leaves";

const DECAYING: &str = "decaying";
const PERSISTENT: &str = "persistent";
/// The template's own measure of how far a log is, and the value at which it lets a leaf decay.
const DISTANCE: &str = "distance";
const TOO_FAR: &str = "7";

/// For a change no other block has to hear of.
const QUIET: BlockUpdateFlags = BlockUpdateFlags::CLIENTS;

/// The silverwood's sparkle: its size and its colour's number.
const SPARKLE_SIZE: f32 = 2.0;
const SPARKLE_KIND: i32 = 7;

static WATER: OnceLock<ParticleKey> = OnceLock::new();
/// The greatwood's leaves and the silverwood's.
static OURS: OnceLock<[BlockKey; 2]> = OnceLock::new();

/// The logs and leaves that went, with how far around them leaves are to be marked. The hook that hears of
/// it can write nothing, so the level's tick does.
static GONE: Mutex<Queue<i32>> = Mutex::new(Queue::new());

pub fn register(r: &mut dyn Registrar) {
    let _ = WATER.set(r.particle_key("minecraft:dripping_water"));
    r.block_part_tag(LOGS, Holds(LOG_REACH));
    r.block_part_tag(LEAVES, Holds(LEAF_REACH));
    for log in [GREATWOOD_LOG, SILVERWOOD_LOG] {
        let log = r.block_key(log);
        r.block_part(log, Log);
    }
    let ours = [GREATWOOD_LEAVES, SILVERWOOD_LEAVES].map(|leaves| r.block_key(leaves));
    for leaves in ours {
        r.block_part(leaves, Leaves);
    }
    let _ = OURS.set(ours);
}

/// Any log or leaf, of any mod: when it goes, ours this far around it are looked at.
struct Holds(i32);

#[mod_api::horizon_part]
impl BlockPart for Holds {
    fn affect_neighbors_after_removal(
        &self,
        _: &dyn LevelHost,
        event: &mut AffectNeighborsAfterRemovalEvent<'_>,
    ) {
        let BlockPos { x, y, z } = event.pos;
        held::lock(&GONE).push(event.dimension.key().id(), [x, y, z], self.0);
    }
}

struct Log;

#[mod_api::horizon_part]
impl BlockPart for Log {
    fn fire_odds(&self, _: &dyn LevelHost, _: &mut FireOddsEvent) -> Option<(i32, i32)> {
        Some(FIRE_ODDS)
    }
}

struct Leaves;

#[mod_api::horizon_part]
impl BlockPart for Leaves {
    fn fire_odds(&self, _: &dyn LevelHost, _: &mut FireOddsEvent) -> Option<(i32, i32)> {
        Some(FIRE_ODDS)
    }

    /// Instead of the template's, which goes by its own distance. A leaf that decays is left to it, with that
    /// distance set: it drops what the loot table says and tells other mods.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        if !corners(pos, LOG_REACH)
            .iter()
            .all(|at| level.is_loaded(*at))
        {
            return Flow::Cancel;
        }
        let is = |key| level.state_property(event.state, key) == Some("true");
        let (decaying, persistent) = (is(DECAYING), is(PERSISTENT));
        match tick(decaying, persistent, pos, |at| cell(level, at)) {
            Tick::Leave => Flow::Cancel,
            Tick::Settle => {
                level.set_block_property(pos, DECAYING, "false", QUIET.bits());
                Flow::Cancel
            }
            Tick::Decay => {
                level.set_block_property(pos, DISTANCE, TOO_FAR, QUIET.bits());
                Flow::Continue
            }
        }
    }
}

fn cell(level: &dyn LevelHost, pos: [i32; 3]) -> Cell {
    let Some(state) = level.block_state(pos) else {
        return Cell::Other;
    };
    let is = |tag| level.block_in_tag(state.block(), tag) == Some(true);
    if is(LOGS) {
        Cell::Log
    } else if is(LEAVES) {
        Cell::Leaves
    } else {
        Cell::Other
    }
}

/// The server stopped.
pub fn stopped() {
    held::lock(&GONE).clear();
}

/// `level_tick_post` on a server: marks the leaves around the logs and leaves that went.
pub fn mark(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    for (pos, reach) in held::take(host, level, &GONE) {
        if !corners(pos, reach)
            .iter()
            .all(|at| level.is_loaded(host, *at))
        {
            continue;
        }
        for at in around(pos, reach) {
            let Some(new) = marked(host, level, at) else {
                continue;
            };
            if let Err(error) = level.set_block(host, at, new, QUIET) {
                log::warn!("the leaves at {at:?} were not marked: {error:?}");
            }
        }
    }
}

/// The state of our leaf at `pos` once it is marked; none if nothing there is to be marked.
fn marked(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<BlockState> {
    let state = level.block_state(host, pos)?;
    let id = state.block().id(host);
    if id != GREATWOOD_LEAVES && id != SILVERWOOD_LEAVES {
        return None;
    }
    let states = host.block_states();
    let is = |key| state.property(&states, key).ok().flatten() == Some("true");
    if !marks(is(DECAYING), is(PERSISTENT)) {
        return None;
    }
    state.with(&states, DECAYING, "true").ok()
}

/// `block_animate_tick`: rain drips from our leaves, and the silverwood's sparkle.
/// The game gives its own leaves their drops by name, so not to a copy of them.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some([greatwood, silverwood]) = OURS.get() else {
        return;
    };
    let block = event.state.block();
    if block != *greatwood && block != *silverwood {
        return;
    }
    if event.random.next_int_bound(DRIP_ODDS) == Ok(1)
        && drips(host, event.pos) == Some(true)
        && let Some(water) = WATER.get()
    {
        let at = drip_at(
            event.pos,
            std::array::from_fn(|_| event.random.next_float()),
        );
        host.add_particle(&ParticleOptions::simple(*water), at, [0.0; 3]);
    }
    if block == *silverwood && event.random.next_int_bound(SPARKLE_ODDS) == Ok(0) {
        let at = sparkle_at(
            event.pos,
            std::array::from_fn(|_| event.random.next_float()),
        );
        particle_light::sparkle(host, at, SPARKLE_SIZE, SPARKLE_KIND, 0.0);
    }
}

/// Whether it rains on the leaf at `pos` and nothing solid is right under it.
fn drips(host: &dyn ClientHost, [x, y, z]: [i32; 3]) -> Option<bool> {
    let level = host.client_session().client_level()?;
    let (above, below) = ([x, y + 1, z], [x, y - 1, z]);
    Some(
        level.is_raining(host)?
            && level.can_see_sky(host, above)?
            && level.precipitation_at(host, above)? == BiomePrecipitation::Rain
            && level.block_face_sturdy(host, below, BlockFace::Up, SupportType::Full) != Some(true),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_log_that_went_waits_for_the_part_that_held_it() {
        held::tests::each_part_works_its_own(&GONE, || LOG_REACH);
    }
}
