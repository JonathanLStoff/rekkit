//! What redstone tells the block breaker, the block placer and the item dropper to do. It waits
//! for the end of their level's tick, as the original's block events do: the engine refuses a
//! stand-in's action while a player has their turn, and a block's own hook cannot drop an item.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::world::six_ways::{Direction as Way, named, towards_player};
use rekkit_hooks::game::Game;

use super::{block_placer, blockbreaker, item_dropper};

pub const FACING: &str = "facing";
/// The player who breaks and places.
const STAND_IN: u128 = 0x6f70_656e_626c_4f63_8b73_776f_726c_6421;
/// A break tells the breaker of a change again, in the same tick. What still goes on after this
/// many rounds goes on in the next tick.
const ROUNDS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Break,
    Place,
    Drop,
}

/// By the name of the dimension.
#[derive(Default)]
struct Machines {
    waiting: HashMap<String, Vec<([i32; 3], Act)>>,
    /// The placers and droppers with a signal. As the original's, not saved.
    powered: HashSet<(String, [i32; 3])>,
}

static MACHINES: LazyLock<Mutex<Machines>> = LazyLock::new(Mutex::default);

fn machines() -> MutexGuard<'static, Machines> {
    MACHINES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A neighbour changed. The breaker acts at every change while it has a signal, the others when
/// the signal comes.
pub fn neighbour_changed(level: &dyn LevelWriteHost, event: &NeighborChangedV2Event, act: Act) {
    let BlockPos { x, y, z } = event.pos;
    let pos = [x, y, z];
    let signal = level.has_neighbor_signal(pos);
    let dimension = event.dimension.key().id().to_string();
    let mut machines = machines();
    if act != Act::Break {
        let place = (dimension.clone(), pos);
        let acts = if signal {
            machines.powered.insert(place)
        } else {
            machines.powered.remove(&place);
            false
        };
        if !acts {
            return;
        }
    } else if !signal {
        return;
    }
    let waiting = machines.waiting.entry(dimension).or_default();
    // Today's redstone tells a block of one change several times over.
    if !waiting.contains(&(pos, act)) {
        waiting.push((pos, act));
    }
}

/// Placed, or loaded with its chunk: it has seen no signal yet.
pub fn loaded(host: &HostSide, event: &BlockEntityOnLoadEvent) {
    // In single player the client's copy loads in the same process.
    if let HostSide::Server(_) = host {
        let place = (event.level.dimension_id().to_string(), event.pos);
        machines().powered.remove(&place);
    }
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    if machines().waiting.is_empty() {
        return;
    }
    let mut game = Game::at(host, level);
    let Some(dimension) = level.dimension().id(&*game.host) else {
        return;
    };
    for _ in 0..ROUNDS {
        // An act may tell another machine, or the same one: the lock must be free.
        let Some(now) = machines().waiting.remove(&dimension) else {
            return;
        };
        for (pos, act) in now {
            match act {
                Act::Break => blockbreaker::act(&mut game, pos),
                Act::Place => block_placer::act(&mut game, pos),
                Act::Drop => item_dropper::act(&mut game, pos),
            };
        }
    }
}

/// Nothing carries over into the next world.
pub fn stopped() {
    *machines() = Machines::default();
}

/// It looks at the player who places it.
pub fn placed(level: &dyn LevelHost, event: &StateForPlacementEvent<'_>) -> Option<BlockState> {
    let facing = towards_player(event.context.yaw, event.context.pitch);
    event.state.with(&level.block_states(), FACING, facing).ok()
}

pub fn facing(game: &Game, pos: [i32; 3]) -> Option<Way> {
    named(&game.native_block_property(pos, FACING)?)
}

/// `stack` used by a survival player with nothing else.
pub fn as_player(
    game: &mut Game,
    action: PlayerAction,
    stack: ItemStack,
    eye: [f64; 3],
    [yaw, pitch]: [f32; 2],
) -> Option<ScopedActionResult> {
    let setup = PlayerActionSetup::new(Some(stack), eye, yaw, pitch, false);
    let level = game.level;
    let stand_in = game.host.fake_player(level, STAND_IN, "[OpenBlocks]")?;
    let done = stand_in.perform_action_scoped(game.host, action, setup);
    stand_in.remove_fake(game.host);
    match done {
        Ok(done) => Some(done),
        // Spawn protection, the world's border: nothing is wrong.
        Err(error) => {
            log::debug!("a machine's {action:?} was refused: {error:?}");
            None
        }
    }
}

/// The nine slots of the placer and the dropper, which a pipe reaches from every side.
pub fn nine_slots(r: &mut dyn Registrar, block: &str) {
    let key = r.block_key(block);
    let all: Vec<usize> = (0..9).collect();
    r.block_container(
        &key,
        ModContainer {
            slots: all.len(),
            menu: Some(block.into()),
            faces: std::array::from_fn(|_| all.clone()),
            inputs: all.clone(),
            outputs: all,
        },
    );
}

/// The first slot that holds something, and what.
pub fn first_stack(game: &Game, pos: [i32; 3]) -> Option<(u32, ItemStack)> {
    (0..9).find_map(|slot| Some((slot, game.item_slot(pos, slot)?)))
}

/// Who sneaks does not open the screen (`OpenBlock#onBlockActivated`).
pub fn no_screen_when_sneaking(
    host: &dyn Host,
    event: &UseWithoutItemEvent<'_>,
) -> Option<InteractionResult> {
    let player = host.player(event.click.player)?;
    let sneaks = player.entity().is_shift_key_down(host) == Some(true);
    sneaks.then_some(InteractionResult::Pass)
}
