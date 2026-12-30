//! The sponge in the world.

use std::sync::OnceLock;

use mod_api::*;
use ox::base::config::settings;
use ox::simple::sponge::{DELAYS, Liquid, SMOKE, puff, soak, wait};
use rekkit_hooks::game::Game;

use super::later::{self, Job};

const SPONGE: &str = "openblocks:sponge";
const AIR: &str = "minecraft:air";
const LAVA: &str = "minecraft:lava";
const FIRE: &str = "minecraft:fire";
const WATERLOGGED: &str = "waterlogged";

static PUFF: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = PUFF.set(r.particle_key("minecraft:large_smoke"));
    let sponge = r.block_key(SPONGE);
    let air = r.block_key(AIR);
    r.block_part(sponge, Sponge { air });
}

struct Sponge {
    air: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Sponge {
    /// Only a placed sponge starts at once; one from a command waits for a change or a random tick.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if event.placer.is_some() {
            event.level.block_tick(host, event.pos);
        }
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        self.tick(level, &event.dimension, event.pos, event.state);
        Flow::Cancel
    }

    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        self.tick(level, &event.dimension, event.pos, event.state);
        Flow::Cancel
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        self.clear(level, &event.dimension, event.pos);
    }
}

impl Sponge {
    fn tick(
        &self,
        level: &mut dyn LevelWriteHost,
        dimension: &LevelDimension,
        pos: BlockPos,
        state: BlockState,
    ) {
        self.clear(level, dimension, pos);
        let drawn = level.with_random(|random| random.next_int_bound(DELAYS));
        let drawn = drawn.and_then(Result::ok).unwrap_or(0);
        level.schedule_block_tick([pos.x, pos.y, pos.z], state.block(), wait(drawn));
    }

    fn clear(&self, level: &mut dyn LevelWriteHost, dimension: &LevelDimension, pos: BlockPos) {
        let Ok(air) = BlockState::of(&level.block_states(), self.air, &[]) else {
            return;
        };
        let pos = [pos.x, pos.y, pos.z];
        let lava = soak(pos, settings().sponge.sponge_range, |at| {
            let state = level.block_state(at)?;
            if level.state_fluid_state(state)?.is_empty() {
                return None;
            }
            // A block of today that only holds water stays, dry.
            if level.state_property(state, WATERLOGGED).is_some() {
                level.set_block_property(at, WATERLOGGED, "false", 3);
                return Some(Liquid::Other);
            }
            let liquid = liquid(level.state_block(state)?);
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            level.set_block(at, air, flags).then_some(liquid)
        });
        if lava {
            later::note(dimension, pos, Job::Burn);
        }
    }
}

fn liquid(block: &str) -> Liquid {
    if block == LAVA {
        Liquid::Lava
    } else {
        Liquid::Other
    }
}

/// Empties a cell where the whole game is at hand, for the sponge on a stick.
pub fn take(game: &mut Game, at: [i32; 3]) -> Option<Liquid> {
    if game.level.fluid_state(&*game.host, at)?.is_empty() {
        return None;
    }
    if game.native_block_property(at, WATERLOGGED).is_some() {
        game.native_set_block_property(at, WATERLOGGED, "false");
        return Some(Liquid::Other);
    }
    let liquid = liquid(&game.native_block(at));
    game.set_block(at, AIR).then_some(liquid)
}

/// The sponge at `pos` took lava in.
pub fn burn(game: &mut Game, pos: [i32; 3]) {
    if game.native_block(pos) != SPONGE {
        return;
    }
    game.set_block(pos, FIRE);
    let Some(smoke) = PUFF.get().map(|puff| ParticleOptions::simple(*puff)) else {
        return;
    };
    let level = game.level;
    for _ in 0..SMOKE {
        let rolls = level.with_random(game.host, |random| [(); 3].map(|()| random.next_double()));
        let at = puff(pos, rolls.unwrap_or_default());
        // A count of 0 is one puff that stands still.
        level.send_particles(game.host, &smoke, None, at, [0.0; 3], 0.0, 0);
    }
}
