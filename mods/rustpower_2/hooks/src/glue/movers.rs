// The machines that hand items on: ejector, relay, filter, transposer and item detector. Items go from their
// own slots, or the container in front, into the container (or open space) on the other side.

use super::bridge;
use super::tubes;
use super::world::{Exit, emit, facing, offset, opposite, powered};
use rp2::core::machine_lib::{PlainCatalog, SlotRange};
use rp2::machine::breaker::{BufferedItem, TubeBuffer};
use rp2::machine::ejector::{EJECTOR_SLOTS, TileEjector};
use rp2::machine::filter::{FILTER_SLOTS, TileFilter};
use rp2::machine::item_detector::TileItemDetector;
use rp2::machine::relay::{RELAY_SLOTS, TileRelay};
use rp2::machine::transposer::TileTranspose;
use rp2::{Direction, ItemStack};

use crate::Entity;
use crate::Game;
use mod_api::{Direction as Face, HostBlockStates};

/// The state every one of these keeps between ticks.
pub(super) struct Saved {
    pub(super) flags: u8,
    pub(super) sched: Option<u32>,
    pub(super) buffer: TubeBuffer,
}

impl Saved {
    pub(super) fn load(e: &rp2::ModBlockEntity) -> Self {
        let number = |key: &str| e.nbt.get(key).and_then(|v| v.parse::<u32>().ok());
        let buffer = e.nbt.get("buffer");
        Self {
            flags: number("flags").unwrap_or(0) as u8,
            sched: number("sched"),
            buffer: buffer
                .and_then(|v| serde_json::from_str(v).ok())
                .unwrap_or_default(),
        }
    }

    pub(super) fn store(self, e: &mut rp2::ModBlockEntity) {
        e.nbt.insert("flags".into(), self.flags.to_string());
        let buffer = (!self.buffer.is_empty())
            .then(|| serde_json::to_string(&self.buffer).ok())
            .flatten();
        let sched = self.sched.map(|t| t.to_string());
        for (key, value) in [("sched", sched), ("buffer", buffer)] {
            match value {
                Some(v) => e.nbt.insert(key.into(), v),
                None => e.nbt.remove(key),
            };
        }
    }
}

/// Counts a scheduled tick down; true on the tick it fires.
pub(super) fn due(sched: &mut Option<u32>) -> bool {
    match sched {
        Some(t) if *t <= 1 => true,
        Some(t) => {
            *t -= 1;
            false
        }
        None => false,
    }
}

fn slots<const N: usize>(items: &[Option<ItemStack>]) -> [Option<ItemStack>; N] {
    std::array::from_fn(|i| items.get(i).cloned().flatten())
}

fn put_slots(items: &mut Vec<Option<ItemStack>>, contents: &[Option<ItemStack>]) {
    items.resize(contents.len().max(items.len()), None);
    items[..contents.len()].clone_from_slice(contents);
}

fn machine_flags(bits: u8) -> rp2::machine::base::MachineFlags {
    rp2::machine::base::MachineFlags::from_bits(bits)
}

fn face_toward(d: Direction) -> Face {
    match d {
        Direction::Down => Face::Down,
        Direction::Up => Face::Up,
        Direction::North => Face::North,
        Direction::South => Face::South,
        Direction::West => Face::West,
        Direction::East => Face::East,
    }
}

/// The container in front, as the slot list the domain picks from.
pub(super) struct Source {
    pub(super) pos: [i32; 3],
    pub(super) face: Face,
    slots: Vec<usize>,
    pub(super) before: Vec<Option<ItemStack>>,
    /// Whether a container is there at all.
    pub(super) found: bool,
}

impl Source {
    pub(super) fn read(game: &mut Game, pos: [i32; 3], front: Direction) -> Self {
        let pos = offset(pos, front);
        let face = face_toward(opposite(front));
        let seen = game.native_container_slots(pos, face);
        let found = seen.is_some();
        let seen = seen.unwrap_or_default();
        Self {
            found,
            pos,
            face,
            slots: seen.iter().map(|s| s.slot).collect(),
            before: seen
                .iter()
                .map(|s| s.stack.as_ref().map(bridge::stack))
                .collect(),
        }
    }

    /// Takes from the container what is missing from `after`.
    pub(super) fn apply(&self, game: &mut Game, after: &[Option<ItemStack>]) {
        for (i, (old, new)) in self.before.iter().zip(after).enumerate() {
            let old = old.as_ref().map_or(0, |s| s.count);
            let new = new.as_ref().map_or(0, |s| s.count);
            if old > new {
                game.native_extract_item(self.pos, self.face, self.slots[i], old - new);
            }
        }
    }
}

pub fn ejector(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let on = powered(game, pos);
    let mut saved = Saved::load(&e);
    let mut t = TileEjector::new(front);
    t.flags = machine_flags(saved.flags);
    t.scheduled_tick = saved.sched;
    t.buffer = saved.buffer;
    t.contents = slots::<EJECTOR_SLOTS>(&e.items);
    let mut exit = Exit::new(pos, front);
    let mut out = |item: &BufferedItem| exit.hand(game, item);
    t.on_neighbor_change(on, &mut out);
    if due(&mut t.scheduled_tick) {
        t.on_tile_tick(&mut out);
    }
    exit.back_to(&mut t.buffer);
    put_slots(&mut e.items, &t.contents);
    saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(&mut e);
    bridge::store(game, &before, &e, entity);
}

pub fn relay(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let mut saved = Saved::load(&e);
    let mut t = TileRelay::new(front);
    t.flags = machine_flags(saved.flags);
    t.scheduled_tick = saved.sched;
    t.buffer = saved.buffer;
    t.contents = slots::<RELAY_SLOTS>(&e.items);
    t.on_neighbor_change(powered(game, pos));
    let mut exit = Exit::new(pos, front);
    let mut out = |item: &BufferedItem| exit.hand(game, item);
    t.tick(&mut out);
    exit.back_to(&mut t.buffer);
    put_slots(&mut e.items, &t.contents);
    saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(&mut e);
    bridge::store(game, &before, &e, entity);
}

/// The filter at an entity, facing its output `back`.
pub(super) fn load_filter(e: &rp2::ModBlockEntity, back: Direction) -> TileFilter {
    let saved = Saved::load(e);
    let mut t = TileFilter::new(back);
    t.flags = machine_flags(saved.flags);
    t.scheduled_tick = saved.sched;
    t.buffer = saved.buffer;
    t.contents = slots::<FILTER_SLOTS>(&e.items);
    t.color = e.nbt.get("color").and_then(|v| v.parse().ok()).unwrap_or(0);
    t
}

pub(super) fn save_filter(t: TileFilter, e: &mut rp2::ModBlockEntity) {
    let saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(e);
}

pub fn filter(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let back = opposite(front);
    let on = powered(game, pos);
    let mut t = load_filter(&e, back);
    let mut exit = Exit::new(pos, back);
    if t.on_power_change(on) {
        let source = Source::read(game, pos, front);
        let mut inv = source.before.clone();
        let range = SlotRange::all(inv.len());
        let mut out = |item: &BufferedItem| exit.hand(game, item);
        t.handle_extract(&mut inv, range, &PlainCatalog, &mut out);
        source.apply(game, &inv);
        // Schedules the tick that ends the pulse.
        t.scheduled_tick = t.scheduled_tick.or(Some(5));
    }
    if due(&mut t.scheduled_tick) {
        let mut out = |item: &BufferedItem| exit.hand(game, item);
        t.on_tile_tick(&mut out);
    }
    exit.back_to(&mut t.buffer);
    save_filter(t, &mut e);
    bridge::store(game, &before, &e, entity);
}

pub(super) fn load_transposer(e: &rp2::ModBlockEntity, back: Direction) -> TileTranspose {
    let saved = Saved::load(e);
    let mut t = TileTranspose::new(back);
    t.flags = machine_flags(saved.flags);
    t.scheduled_tick = saved.sched;
    t.buffer = saved.buffer;
    t
}

pub(super) fn save_transposer(t: TileTranspose, e: &mut rp2::ModBlockEntity) {
    let saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(e);
}

/// Takes the dropped items in `bounds` into the buffer, then removes their entities. `passive` is
/// the contact path, which the domain only allows unpowered with an empty buffer.
fn suck_items(
    game: &mut Game,
    t: &mut TileTranspose,
    exit: &mut Exit,
    bounds: [f64; 6],
    passive: bool,
) {
    let low = [bounds[0], bounds[1], bounds[2]];
    let high = [bounds[3], bounds[4], bounds[5]];
    let found = game
        .level
        .entities_in(&*game.host, low, high)
        .unwrap_or_default();
    let mut taken = Vec::new();
    let mut stacks = Vec::new();
    for entity in found {
        let Some(item) = game.host.item_entity(entity) else {
            continue;
        };
        let Some(lying) = item.stack(game.host) else {
            continue;
        };
        let stack = bridge::stack(&game.stack(&lying));
        if stack.count > 0 {
            stacks.push(stack);
            taken.push(entity);
        }
    }
    if stacks.is_empty() {
        return;
    }
    let mut out = |item: &BufferedItem| exit.hand(game, item);
    let count = if passive {
        t.on_entity_collide(stacks, &mut out)
    } else {
        t.suck_entities(stacks, &mut out)
    };
    if count > 0 {
        for entity in taken {
            entity.discard(game.host);
        }
    }
}

pub fn transposer(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let back = opposite(front);
    let on = powered(game, pos);
    let mut t = load_transposer(&e, back);
    let mut exit = Exit::new(pos, back);
    let origin = (f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2]));
    if t.on_neighbor_change(on) {
        let source = Source::read(game, pos, front);
        let ahead = offset(pos, front);
        // shortcut: is_solid_render asks any side of the block, the original asks the face toward us.
        let state = game.level.block_state(&*game.host, ahead);
        let solid = state.and_then(|s| game.host.block_states().is_solid_render(s)) == Some(true);
        let block = game.native_block(ahead);
        let tube = tubes::weight(&block).is_some() || tubes::is_inline(&block);
        if TileTranspose::can_suck(solid, source.found || tube) {
            let bounds = TileTranspose::vacuum_bounding_box(front, origin);
            suck_items(game, &mut t, &mut exit, bounds, false);
        } else {
            let mut inv = source.before.clone();
            let range = SlotRange::all(inv.len());
            let mut out = |item: &BufferedItem| exit.hand(game, item);
            t.handle_extract(&mut inv, range, &mut out);
            source.apply(game, &inv);
        }
    } else {
        let bounds = TileTranspose::collision_bounding_box(front, origin);
        suck_items(game, &mut t, &mut exit, bounds, true);
    }
    if due(&mut t.scheduled_tick) {
        let mut out = |item: &BufferedItem| exit.hand(game, item);
        t.on_tile_tick(&mut out);
    }
    exit.back_to(&mut t.buffer);
    save_transposer(t, &mut e);
    bridge::store(game, &before, &e, entity);
}

pub(super) fn load_detector(e: &rp2::ModBlockEntity, back: Direction) -> TileItemDetector {
    let saved = Saved::load(e);
    let number = |key: &str| e.nbt.get(key).and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut t = TileItemDetector::new(back);
    t.set_mode_from_gui(number("mode") as u8);
    t.flags = machine_flags(saved.flags);
    t.scheduled_tick = saved.sched;
    t.buffer = saved.buffer;
    t.count = number("count");
    t.contents = std::array::from_fn(|i| e.items.get(i).cloned().flatten());
    t
}

pub(super) fn save_detector(t: TileItemDetector, e: &mut rp2::ModBlockEntity) {
    e.nbt.insert("count".into(), t.count.to_string());
    let saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(e);
}

/// The item detector: what comes in at its front goes on out of its back, and it pulses
/// redstone for each item or stack, or signals while something is stuck.
pub fn detector(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let back = opposite(facing(game, pos));
    let mut t = load_detector(&e, back);
    t.on_game_tick();
    if due(&mut t.scheduled_tick) {
        let mut exit = Exit::new(pos, back);
        t.on_tile_tick(&mut |item: &BufferedItem| exit.hand(game, item));
        exit.back_to(&mut t.buffer);
    }
    emit(game, pos, t.flags.powered);
    save_detector(t, &mut e);
    bridge::store(game, &before, &e, entity);
}
