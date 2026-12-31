//! `base::carries` asked of a block in the world.

use mod_api::*;
use ox::base::carries;
use ox::gadgets::wrench::Direction as Way;
use rekkit_hooks::game::Game;

/// Whether the block at `pos` carries something on its `face`. Not where the world is not loaded.
pub fn carries(level: &dyn LevelHost, pos: [i32; 3], face: BlockFace) -> bool {
    let Some(state) = level.block_state(pos) else {
        return false;
    };
    let id = level.state_block(state).unwrap_or_default();
    let property = |key: &str| level.state_property(state, key);
    carries::carries(id, full(&level.block_states(), state), way(face), property)
}

/// The same with the whole game at hand, on either side.
pub fn carries_in(host: &dyn Host, level: LevelRef, pos: [i32; 3], face: BlockFace) -> bool {
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let states = host.block_states();
    let id = state.block().id(host);
    let property = |key: &str| state.property(&states, key).ok().flatten();
    carries::carries(id.as_ref(), full(&states, state), way(face), property)
}

/// `carries_in` for who has a `Game`.
pub fn carries_to(game: &Game, pos: [i32; 3], face: BlockFace) -> bool {
    carries_in(&*game.host, game.level, pos, face)
}

/// Whether a trapdoor of 1.7.10 can be hung on the block at `pos`; None where it is not loaded.
pub fn holds_trapdoor(level: &dyn LevelHost, pos: [i32; 3]) -> Option<bool> {
    let state = level.block_state(pos)?;
    let id = level.state_block(state).unwrap_or_default();
    let property = |key: &str| level.state_property(state, key);
    let full = full(&level.block_states(), state);
    Some(carries::holds_trapdoor(id, full, property))
}

/// `Block#isNormalCube`.
fn full(states: &BlockStates<'_>, state: BlockState) -> bool {
    states.is_solid_render(state) == Some(true) && states.is_redstone_conductor(state) == Some(true)
}

fn way(face: BlockFace) -> Way {
    match face {
        BlockFace::Down => Way::Down,
        BlockFace::Up => Way::Up,
        BlockFace::North => Way::North,
        BlockFace::South => Way::South,
        BlockFace::West => Way::West,
        _ => Way::East,
    }
}
