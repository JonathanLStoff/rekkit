//! The rope ladder in the world. Its shapes are in its block file: the slab stops players and
//! things; what lets a player through again is set before each of their ticks.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex, OnceLock, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::simple::ropeladder::{column, drops, falls, goes_along, opposite, placed, slab, stops};
use rekkit_hooks::game::Game;

use super::later::{self, Job};
use crate::imaginary::walk;

pub const ROPE: &str = "openblocks:ropeladder";
const FACINGS: [&str; 4] = ["north", "south", "west", "east"];
const AIR: [&str; 3] = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];

/// The engine takes no more boxes than this for one player.
const MOST_BOXES: usize = 64;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let rope = r.block_key(ROPE);
    r.block_part(rope, RopeLadder);
}

struct RopeLadder;

#[mod_api::horizon_part]
impl BlockPart for RopeLadder {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = placed(name(event.context.face));
        Some(facing.and_then(|facing| {
            let states = level.block_states();
            event.state.with(&states, "facing", facing).ok()
        }))
    }

    /// The rest of the stack goes into the cells below, one item each.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let (Some(placer), Some(stack)) = (event.placer, event.stack) else {
            return;
        };
        let Some(player) = placer.uuid(host).and_then(|player| host.player(player)) else {
            return;
        };
        let mut game = Game::at(host, event.level);
        let used = hang(
            &mut game,
            event.pos,
            event.state,
            stack.count(),
            Some(player),
        );
        if used > 0 && player.is_creative(&*game.host) != Some(true) {
            pay(game.host, placer, used);
        }
    }

    fn is_ladder(&self, _: &dyn LoopContext, event: &mut IsLadderEvent) {
        event.ladder = true;
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let at = [x, y, z];
        let Some(back) = level
            .state_property(event.state, "facing")
            .and_then(opposite)
        else {
            return;
        };
        let behind = match back {
            "north" => [x, y, z - 1],
            "south" => [x, y, z + 1],
            "west" => [x - 1, y, z],
            _ => [x + 1, y, z],
        };
        // One whose upper neighbour just went drops its item at the end of the tick instead.
        if falls(
            holds(level, behind, is_air),
            holds(level, [x, y + 1, z], |block| block == ROPE),
        ) && !later::waits(&event.dimension, at, Job::Rope)
        {
            level.remove_block(at, false);
        }
    }

    fn affect_neighbors_after_removal(
        &self,
        level: &dyn LevelHost,
        event: &mut AffectNeighborsAfterRemovalEvent<'_>,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let below = [x, y - 1, z];
        if goes_along(y - 1, level.min_y()) && holds(level, below, |block| block == ROPE) {
            later::note(&event.dimension, below, Job::Rope);
        }
    }
}

/// Hangs the rest of a stack of `count` below its first one, which hangs at `pos` already, and
/// says how many of them that took. For a block placer and a `/dev/null` too, which place without
/// a player the block would hear of.
pub fn hang(
    game: &mut Game,
    [x, y, z]: [i32; 3],
    state: BlockState,
    count: u32,
    player: Option<PlayerRef>,
) -> u32 {
    let infinite = settings().ladder.infinite_mode;
    let (lowest, _) = game.native_world_height();
    let mut used = 0;
    for y in column(y, lowest, count, infinite) {
        let at = [x, y, z];
        let may = player.is_none_or(|player| player.may_interact(&*game.host, at) == Some(true));
        if !is_air(&game.native_block(at)) || !may {
            break;
        }
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if game.level.set_block(game.host, at, state, flags) != Ok(true) {
            break;
        }
        used += 1;
    }
    if infinite { 0 } else { used }
}

/// `Hooks::block_drops`: what a rope ladder's loot table cannot know.
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if level.state_block(event.state) == Some(ROPE) && drops(settings().ladder.infinite_mode) == 0 {
        event.drops.clear();
    }
}

/// The rope ladder at `pos` goes because the one above it did.
pub fn fall(game: &mut Game, pos: [i32; 3]) {
    if game.native_block(pos) != ROPE || !game.level.remove_block(game.host, pos, false) {
        return;
    }
    for _ in 0..drops(settings().ladder.infinite_mode) {
        if let Some(stack) = game.key(ROPE).map(ItemStack::of) {
            let _ = game.level.pop_resource(game.host, pos, stack);
        }
    }
}

/// Takes `used` rope ladders from the hand that places; the game takes the first one itself.
fn pay(host: &mut dyn ServerHost, placer: EntityRef, used: u32) {
    let Some(living) = host.living(placer) else {
        return;
    };
    let rope = Identifier::parse(ROPE)
        .ok()
        .and_then(|id| host.item_key(&id));
    for hand in [Hand::Main, Hand::Off] {
        let held = living.hand_item(&*host, hand);
        if let Some(mut stack) = held.filter(|stack| Some(stack.item()) == rope) {
            let left = stack.count().saturating_sub(used);
            let _ = stack.set_count(left);
            let _ = living.set_hand_item(host, hand, Some(stack));
            return;
        }
    }
}

fn is_air(block: &str) -> bool {
    AIR.contains(&block)
}

fn holds(level: &dyn LevelHost, at: [i32; 3], what: impl Fn(&str) -> bool) -> bool {
    let state = level.block_state(at);
    state
        .and_then(|state| level.state_block(state))
        .is_some_and(what)
}

fn name(side: Direction) -> &'static str {
    match side {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

/// The state of each facing, looked up once: a player's surroundings are read every tick.
static STATES: OnceLock<Vec<(BlockState, &'static str)>> = OnceLock::new();

fn states(host: &dyn Host) -> Option<&'static [(BlockState, &'static str)]> {
    if STATES.get().is_none() {
        let rope = host.block_key(ROPE)?;
        let states = host.block_states();
        let of = |facing| {
            let state = BlockState::of(&states, rope, &[StateConstraint::new("facing", facing)]);
            Some((state.ok()?, facing))
        };
        let _ = STATES.set(FACINGS.into_iter().filter_map(of).collect());
    }
    STATES.get().map(Vec::as_slice)
}

/// The slabs around a player that do not stop them, because of where they look.
fn open_to(host: &dyn Host, player: EntityRef) -> Option<Vec<[f64; 6]>> {
    let states = states(host)?;
    let level = player.level(host)?;
    let [yaw, _] = player.rotation(host)?;
    let [low, high] = player.bounding_box(host)?;
    // No walk, fall or climb goes farther than a block in the tick to come.
    let [x0, y0, z0] = low.map(|low| low.floor() as i32 - 1);
    let [x1, y1, z1] = high.map(|high| high.floor() as i32 + 1);
    let mut open = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            for z in z0..=z1 {
                let state = level.block_state(host, [x, y, z]);
                let rope = states.iter().find(|&&(rope, _)| Some(rope) == state);
                if let Some(&(_, facing)) = rope
                    && !stops(facing, yaw)
                    && open.len() < MOST_BOXES
                {
                    open.push(slab(facing, [x, y, z]));
                }
            }
        }
    }
    Some(open)
}

/// The players with open boxes now, by side: only they need an empty set.
static OPEN: LazyLock<Mutex<HashSet<(bool, EntityRef)>>> = LazyLock::new(Mutex::default);

/// The engine keeps one set of boxes for a player, and each call replaces it: whatever else of
/// this mod lets players through blocks has to add its boxes here.
pub fn player_tick_pre(host: HostSide, player: PlayerRef) {
    let (server, open) = match &host {
        HostSide::Server(host) => {
            let mut open = open_to(&**host, player.entity()).unwrap_or_default();
            let left = MOST_BOXES - open.len();
            open.extend(walk::open_to(&**host, player, left));
            (true, open)
        }
        HostSide::Client(host) => {
            let open = open_to(&**host, player.entity());
            (false, open.unwrap_or_default())
        }
    };
    let mut players = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (server, player.entity());
    let had = if open.is_empty() {
        players.remove(&key)
    } else {
        !players.insert(key)
    };
    drop(players);
    if open.is_empty() && !had {
        return;
    }
    let _ = match host {
        HostSide::Server(host) => player.entity().set_collision_exclusions(host, &open),
        // Another player's box moves by what the server says.
        HostSide::Client(host) if host.local_player() == Some(player) => {
            host.set_collision_exclusions(&open)
        }
        HostSide::Client(_) => Ok(()),
    };
}
