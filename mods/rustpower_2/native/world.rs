// What a block entity's tick does to the world: redstone in, breaking, placing and handing items
// on. Inlined into runtime.rs by gen_runtime.py, two modules below native_hooks.rs, so it may use
// Game's hook helpers.

use super::bridge;
use super::movers::Saved;
use super::rp2;
use rp2::Direction;
use rp2::machine::base::MachineFlags;
use rp2::machine::breaker::{BufferedItem, TileBreaker, TubeBuffer};

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;
type Stack = super::super::ItemStack;
type Face = horizon_core::geometry::Direction;

pub fn offset(pos: [i32; 3], d: Direction) -> [i32; 3] {
    let v = match d {
        Direction::Down => [0, -1, 0],
        Direction::Up => [0, 1, 0],
        Direction::North => [0, 0, -1],
        Direction::South => [0, 0, 1],
        Direction::West => [-1, 0, 0],
        Direction::East => [1, 0, 0],
    };
    [pos[0] + v[0], pos[1] + v[1], pos[2] + v[2]]
}

pub fn opposite(d: Direction) -> Direction {
    match d {
        Direction::Down => Direction::Up,
        Direction::Up => Direction::Down,
        Direction::North => Direction::South,
        Direction::South => Direction::North,
        Direction::West => Direction::East,
        Direction::East => Direction::West,
    }
}

fn face(d: Direction) -> Face {
    match d {
        Direction::Down => Face::Down,
        Direction::Up => Face::Up,
        Direction::North => Face::North,
        Direction::South => Face::South,
        Direction::West => Face::West,
        Direction::East => Face::East,
    }
}

/// The block state's `facing`; north when it has none.
pub fn facing(game: &Game, pos: [i32; 3]) -> Direction {
    match game.native_block_property(pos, "facing").as_deref() {
        Some("down") => Direction::Down,
        Some("up") => Direction::Up,
        Some("south") => Direction::South,
        Some("west") => Direction::West,
        Some("east") => Direction::East,
        _ => Direction::North,
    }
}

/// Whether one of our blocks puts a signal out of its side `out`.
pub fn signal(block: &str, prop: impl Fn(&str) -> Option<String>, out: Face) -> bool {
    let to = Direction::ALL.into_iter().find(|&d| face(d) == out);
    to.is_some_and(|to| rp2::logic::our_signal(block, prop, to) == Some(true))
}

pub fn powered(game: &mut Game, pos: [i32; 3]) -> bool {
    let dim = game.dim.id();
    game.native_neighbor_signal(dim, pos) > 0
}

pub fn is_air(block: &str) -> bool {
    matches!(
        block,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

/// Blocks a machine may not break.
fn unbreakable(block: &str) -> bool {
    is_air(block)
        || matches!(
            block,
            "minecraft:water"
                | "minecraft:lava"
                | "minecraft:bedrock"
                | "minecraft:barrier"
                | "minecraft:command_block"
                | "minecraft:end_portal"
                | "minecraft:end_portal_frame"
                | "minecraft:nether_portal"
        )
}

pub fn set(game: &mut Game, pos: [i32; 3], block: &str) -> bool {
    let Some(state) = game.pack.assets.registry.default_state(block) else {
        return false;
    };
    let dim = game.dim.id();
    game.native_set_block(dim, pos, state, 3)
}

/// A lamp becomes its dark or lit block as the signal beside it says.
pub fn lamp(game: &mut Game, pos: [i32; 3]) {
    let on = powered(game, pos);
    let Some(new) = rp2::lighting::swapped(&game.native_block(pos), on) else {
        return;
    };
    let kept = ["color", "facing"].map(|key| (key, game.native_block_property(pos, key)));
    if set(game, pos, new) {
        for (key, value) in kept {
            if let Some(value) = value {
                game.native_set_block_property(pos, key, &value);
            }
        }
    }
}

/// Puts `stack` into the container in direction `to` of `pos`, or drops it there when that
/// space is open. False when nothing of it could leave.
pub fn eject(game: &mut Game, pos: [i32; 3], to: Direction, stack: &mut rp2::ItemStack) -> bool {
    let target = offset(pos, to);
    let engine = bridge::engine_stack(stack);
    if is_air(&game.native_block(target)) {
        game.pop_resource(target, engine);
        stack.count = 0;
        return true;
    }
    let left = game.native_insert_item(target, face(opposite(to)), engine);
    let remaining = left.map_or(0, |s| s.count);
    let moved = remaining < stack.count;
    stack.count = remaining;
    moved
}

/// The way out of a machine: into a tube network, a container or open air on one side.
pub struct Exit {
    pos: [i32; 3],
    side: Direction,
    /// What was only partly taken, for the machine's buffer.
    rest: Vec<BufferedItem>,
}

impl Exit {
    pub fn new(pos: [i32; 3], side: Direction) -> Self {
        Self {
            pos,
            side,
            rest: Vec::new(),
        }
    }

    /// `handleItem`: false when nothing of `item` could leave.
    pub fn hand(&mut self, game: &mut Game, item: &BufferedItem) -> bool {
        let target = offset(self.pos, self.side);
        let block = game.native_block(target);
        let mut left = item.clone();
        if super::tubes::weight(&block).is_some() {
            super::tubes::send(game, self.pos, target, &mut left);
        } else if super::tubes::is_inline(&block) {
            // These take items only from a tube.
            return false;
        } else if is_air(&block) || accepts(game, target) {
            eject(game, self.pos, self.side, &mut left.item);
        } else {
            return false;
        }
        let sent = left.item.count < item.item.count;
        if sent && left.item.count > 0 {
            self.rest.push(left);
        }
        sent
    }

    /// What was partly taken waits in `buffer` for the next try.
    pub fn back_to(self, buffer: &mut TubeBuffer) {
        for item in self.rest {
            buffer.add_bounce(item);
        }
    }
}

/// `drainBuffer`: sends what `buffer` holds out of `side` until something is refused.
pub fn flush(game: &mut Game, pos: [i32; 3], side: Direction, buffer: &mut TubeBuffer) {
    let mut exit = Exit::new(pos, side);
    while let Some(item) = buffer.last().cloned() {
        if !exit.hand(game, &item) {
            buffer.plugged = true;
            break;
        }
        buffer.pop();
    }
    exit.back_to(buffer);
}

/// Turns the machine's redstone output on or off; it is a dispenser's `triggered`.
pub fn emit(game: &mut Game, pos: [i32; 3], on: bool) {
    if game.native_set_block_property(pos, "triggered", if on { "true" } else { "false" }) {
        let dim = game.dim.id();
        game.native_update_signal_neighbors(dim, pos);
    }
}

fn accepts(game: &Game, pos: [i32; 3]) -> bool {
    game.world
        .block_entities
        .contains_key(&(pos[0], pos[1], pos[2]))
}

/// Turns the block state's `facing` and redstone into the NBT keys the domain's glue reads.
fn sense(game: &mut Game, pos: [i32; 3], e: &mut rp2::ModBlockEntity) -> Direction {
    let front = facing(game, pos);
    let index = Direction::ALL.iter().position(|&d| d == front).unwrap_or(2);
    e.nbt.insert("facing".into(), index.to_string());
    let on = powered(game, pos);
    e.nbt
        .insert("powered".into(), if on { "1" } else { "0" }.into());
    front
}

/// What the block at `pos` drops when it is broken now, with `tool` if any: its loot table,
/// what mods make of that, and what a shulker box or named block keeps on its item.
pub fn drops(game: &mut Game, pos: [i32; 3], tool: Option<&Stack>) -> Vec<Stack> {
    let state = game.world.block(pos[0], pos[1], pos[2]);
    let block = game.native_block(pos);
    let key = (pos[0], pos[1], pos[2]);
    if let Some(entity) = game.world.block_entities.get(&key).cloned() {
        let name = game.world.block_names.get(&key).cloned();
        game.pending.record(pos, &entity, &block, name);
    }
    let mut drops = game.block_loot_at(pos, state, tool);
    for stack in &mut drops {
        game.pending.attach(pos, stack);
    }
    game.pending.clear(pos);
    drops
}

/// A player breaks the machine at `pos`: what it has in hand drops.
pub fn spill(game: &mut Game, pos: [i32; 3]) {
    if !game.native_block(pos).starts_with("rustpower_2:") {
        return;
    }
    // A project table takes back the result it offers.
    super::table::viewers(game, pos, 0);
    let Some(before) = bridge::copy(game, pos) else {
        return;
    };
    let mut after = before.clone();
    let items = rp2::machines::take_buffered(&mut after.nbt);
    if items.is_empty() {
        return;
    }
    bridge::save(game, pos, &before, &after);
    for item in &items {
        game.pop_resource(pos, bridge::engine_stack(item));
    }
}

/// Breaks the block in front on a redstone pulse; its drops leave by the back.
pub fn breaker(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let on = powered(game, pos);
    let saved = Saved::load(&e);
    let mut t = TileBreaker::new(opposite(front));
    t.flags = MachineFlags::from_bits(saved.flags);
    t.scheduled_tick = saved.sched;
    t.buffer = saved.buffer;
    let ahead = offset(pos, front);
    // Rolled only on the pulse that breaks it.
    let broken = if on && !t.flags.powered && !t.flags.active {
        let block = game.native_block(ahead);
        let breaks = !unbreakable(&block) && !block.starts_with("rustpower_2:frame");
        breaks.then(|| drops(game, ahead, None).iter().map(bridge::stack).collect())
    } else {
        None
    };
    if broken.is_some() {
        set(game, ahead, "minecraft:air");
    }
    let mut exit = Exit::new(pos, opposite(front));
    let mut out = |item: &BufferedItem| exit.hand(game, item);
    t.on_neighbor_change(on, broken, &mut out);
    if super::movers::due(&mut t.scheduled_tick) {
        t.on_tile_tick(&mut out);
    }
    exit.back_to(&mut t.buffer);
    let saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(&mut e);
    bridge::store(&before, &e, entity);
}

pub fn igniter(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(entity);
    let mut e = before.clone();
    let front = sense(game, pos, &mut e);
    let ahead = offset(pos, front);
    rp2::machine::glue::tick_igniter(&mut e);
    match e.nbt.remove("front_action").as_deref() {
        Some("fire") if is_air(&game.native_block(ahead)) => {
            set(game, ahead, "minecraft:fire");
        }
        Some("extinguish") if game.native_block(ahead).ends_with("fire") => {
            set(game, ahead, "minecraft:air");
        }
        _ => {}
    }
    bridge::store(&before, &e, entity);
}

/// The deployer places the first block item it holds in the space ahead.
pub fn deployer(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(entity);
    let mut e = before.clone();
    let front = sense(game, pos, &mut e);
    let ahead = offset(pos, front);
    rp2::machine::glue::tick_deployer(&mut e);
    if e.nbt.remove("front_action").is_some() && is_air(&game.native_block(ahead)) {
        let slot = e.items.iter().position(|s| {
            s.as_ref().is_some_and(|s| {
                game.pack
                    .assets
                    .registry
                    .default_state(&s.item_id)
                    .is_some()
            })
        });
        if let Some(slot) = slot {
            let id = e.items[slot].as_ref().map(|s| s.item_id.clone());
            if id.is_some_and(|id| set(game, ahead, &id)) {
                e.nbt.insert("front_used".into(), slot.to_string());
            }
        }
    }
    bridge::store(&before, &e, entity);
}
