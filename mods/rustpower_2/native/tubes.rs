// Pneumatic tubes. An item handed to one travels: each tube holds what is inside it, moves it on
// every tick and picks the way to the closest thing that takes it (`TubeFlow`, `TileTube`,
// `TileAccel`; spec 2.4). What nobody takes goes back to a machine that sent it.

use super::bridge;
use super::rp2;
use super::world::{facing, offset, opposite};
use horizon_assets::item_model::DisplayContext;
use horizon_world::nbt::Tag;
use rp2::core::machine_lib::PlainCatalog;
use rp2::machine::base::MachineFlags;
use rp2::machine::breaker::{BufferedItem, TUBE_STATE_BOUNCE};
use rp2::machine::magtube::{ACCEL_CAPSULE_POWER, ACCEL_POWER_PER_ITEM, Accelerator, TubeItem};
use rp2::machine::tube_flow::{FlowContext, Load, MODE_NORMAL, MODE_RETRIEVE, Tube};
use rp2::machines::regulator::REGULATOR_SLOTS;
use rp2::machines::sorter::{TUBE_STATE_ENTER, color_to_tag, tag_to_color};
use rp2::tubes::joins;
use rp2::tubes::route::{self, Beyond};
use rp2::{BluePowerConductor, Direction};
use std::collections::HashSet;

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;
type Draw = super::super::BlockEntityDraw;
type Nbt = horizon_world::nbt::Compound;
type Face = horizon_core::geometry::Direction;

const MAX_TUBES: usize = 512;
/// What a tube holds, and whose turn it is among equal ways out, in its block entity.
const LOAD: &str = "tube";
const TURN: &str = "tube_dir";
/// As many as the original sends to clients (`sendItemUpdate`).
const SHOWN: usize = 6;
const CAPSULE: &str = "rustpower_2:block/tube_capsule";

/// What a tube block adds to the cost of a way through it, or None for anything else.
pub fn weight(block: &str) -> Option<u32> {
    Some(match block.strip_prefix("rustpower_2:")? {
        "pneumatic_tube"
        | "redstone_tube"
        | "frame_tube"
        | "frame_redstone_tube"
        | "magtube"
        | "accelerator" => 0,
        "restrictor_tube" => rp2::RESTRICTOR_TUBE_WEIGHT,
        _ => return None,
    })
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

/// Whether the block at `at` has a tube connection on side `d`: an accelerator only along its
/// facing.
fn open(game: &Game, at: [i32; 3], d: Direction) -> bool {
    if game.native_block(at) != "rustpower_2:accelerator" {
        return true;
    }
    let axis = facing(game, at);
    d == axis || d == opposite(axis)
}

/// The paint and connection class of the tube or accelerator at `at`.
fn class(game: &Game, at: [i32; 3]) -> Option<(u8, u8)> {
    let block = game.native_block(at);
    weight(&block)?;
    let paint = game.native_block_property(at, "paint").unwrap_or_default();
    let paint = joins::paint_number(&paint);
    Some((paint, joins::class(&block, paint)?))
}

/// Joins the tube at `pos` to what is beside it, for the mod's own neighbours: the engine sees
/// to the rest, and does not know paints or a machine's closed sides.
pub fn join(game: &mut Game, pos: [i32; 3]) {
    let Some((_, mine)) = class(game, pos) else {
        return;
    };
    for d in Direction::ALL {
        let next = offset(pos, d);
        let block = game.native_block(next);
        let state = |key: &str| game.native_block_property(next, key);
        if let Some(joined) = joins::joins(mine, &block, opposite(d), state) {
            let joined = if joined { "true" } else { "false" };
            game.native_set_block_property(pos, joins::named(d), joined);
        }
    }
}

/// The side of the mod's own that `to` is.
pub fn toward(to: Face) -> Option<Direction> {
    Direction::ALL.into_iter().find(|&d| face(d) == to)
}

/// The property and value the tube `block` takes for its neighbour `other` towards `to`; None
/// for the engine to decide.
pub fn shape(
    block: &str,
    own: impl Fn(&str) -> Option<String>,
    to: Face,
    other: &str,
    theirs: impl Fn(&str) -> Option<String>,
) -> Option<(&'static str, &'static str)> {
    if block == "rustpower_2:accelerator" {
        return None;
    }
    let mine = joins::class(block, joins::paint_number(&own("paint")?))?;
    let to = toward(to)?;
    let joined = joins::joins(mine, other, opposite(to), theirs)?;
    Some((joins::named(to), if joined { "true" } else { "false" }))
}

/// Paints the tube at `pos`; false when it is no tube or has that paint already.
pub fn paint(game: &mut Game, pos: [i32; 3], color: &str) -> bool {
    let painted = weight(&game.native_block(pos)).is_some()
        && game.native_set_block_property(pos, "paint", color);
    if painted {
        join(game, pos);
        for d in Direction::ALL {
            join(game, offset(pos, d));
        }
    }
    painted
}

/// Machines that stand in a tube line: tubes bring them items at one end, never into the
/// template slots a hopper would see.
pub fn is_inline(block: &str) -> bool {
    matches!(
        block.strip_prefix("rustpower_2:"),
        Some(
            "filter"
                | "item_detector"
                | "manager"
                | "regulator"
                | "retriever"
                | "sorting_machine"
                | "sortron"
                | "transposer"
        )
    )
}

/// Whether the machine `block` sends out of its side `side`, `front` being its front: what it
/// sent and nobody took comes back there.
fn sends_from(block: &str, front: Direction, side: Direction) -> bool {
    match block.strip_prefix("rustpower_2:") {
        Some("ejector" | "relay") => side == front,
        Some("block_breaker") => side == opposite(front),
        _ => is_inline(block) && side == opposite(front),
    }
}

/// An item on its way: with `priority`, only managers may take it (`TubeItem.priority`).
struct Parcel {
    item: BufferedItem,
    priority: u32,
}

/// `item` arriving by tube at side `side` of the machine at `at`, in tube state `state`: how
/// many it takes, or None when that is no machine that knows tubes, or it is to be used as a
/// plain container. It hands them on in its own tick. Without `real` nothing changes.
fn enter(
    game: &mut Game,
    at: [i32; 3],
    side: Direction,
    parcel: &Parcel,
    state: i32,
    real: bool,
) -> Option<u32> {
    let item = &parcel.item;
    let block = game.native_block(at);
    let front = facing(game, at);
    let back = opposite(front);
    let sent = sends_from(&block, front, side);
    if !is_inline(&block) {
        // The side it sends from is no way to its slots.
        return sent.then(|| bounce(game, at, item, state, real));
    }
    if block == "rustpower_2:manager" {
        let took = if side == back {
            super::machines::manager_accept(game, at, item, parcel.priority, real)
        } else {
            0
        };
        if took > 0 || !sent {
            return Some(took);
        }
    }
    if sent {
        return Some(bounce(game, at, item, state, real));
    }
    let retrieved = state == i32::from(MODE_RETRIEVE) && block == "rustpower_2:retriever";
    if state != TUBE_STATE_ENTER && !retrieved {
        return Some(0);
    }
    let Some(before) = bridge::copy(game, at).filter(|_| side == front) else {
        return Some(0);
    };
    let mut e = before.clone();
    let mut later = |_: &BufferedItem| false;
    let stack = item.item.clone();
    let all = stack.count;
    let took = match block.as_str() {
        "rustpower_2:retriever" => {
            let mut t = super::logistics::load_retriever(&e, back);
            let took = t.tube_item_enter(side, state, stack, item.color, &PlainCatalog);
            if took {
                super::logistics::save_retriever(t, &mut e);
            }
            if took { all } else { 0 }
        }
        // It leaves alone what a manager asked for.
        "rustpower_2:sorting_machine" if parcel.priority == 0 => {
            let volts = super::power::volts(&e);
            let mut t = super::logistics::load_sorter(&e, back, volts);
            let took = t.tube_item_enter(
                side,
                TUBE_STATE_ENTER,
                stack,
                item.color,
                &PlainCatalog,
                &mut later,
            );
            if took {
                t.scheduled_tick = Some(1);
                super::logistics::save_sorter(&t, &mut e);
                if real {
                    super::power::spend(game, at, t.power_drawn);
                }
            }
            if took { all } else { 0 }
        }
        "rustpower_2:filter" => {
            let mut t = super::movers::load_filter(&e, back);
            let item = item.clone();
            let took = t.tube_item_enter(side, TUBE_STATE_ENTER, item, &PlainCatalog, &mut later);
            if took {
                t.scheduled_tick = Some(1);
                super::movers::save_filter(t, &mut e);
            }
            if took { all } else { 0 }
        }
        "rustpower_2:transposer" => {
            let mut t = super::movers::load_transposer(&e, back);
            let took = t.tube_item_enter(side, TUBE_STATE_ENTER, item.clone(), &mut later);
            if took {
                t.scheduled_tick = Some(1);
                super::movers::save_transposer(t, &mut e);
            }
            if took { all } else { 0 }
        }
        "rustpower_2:item_detector" => {
            let mut t = super::movers::load_detector(&e, back);
            // It is only stuck once its own tick finds no way on.
            let was = t.flags.powered;
            let took = t.tube_item_enter(side, TUBE_STATE_ENTER, item.clone(), &mut later);
            t.flags.powered = was;
            if took {
                t.scheduled_tick = Some(1);
                super::movers::save_detector(t, &mut e);
            }
            if took { all } else { 0 }
        }
        // Told to wait for items, it takes as many as were asked for.
        "rustpower_2:sortron" => {
            let (mut t, saved) = super::machines::load_sortron(&e, back);
            let asked = t.item_qty;
            t.tube_item_enter(side, TUBE_STATE_ENTER, stack, item.color);
            let took = u32::from(asked - t.item_qty);
            if took > 0 {
                if real {
                    super::power::spend(game, at, t.power_drawn);
                }
                super::machines::save_sortron(t, saved, &mut e);
            }
            took
        }
        "rustpower_2:regulator" if e.items.len() >= REGULATOR_SLOTS => {
            let mut t = super::logistics::load_regulator(&e, back);
            let took = t.accept(&stack, &PlainCatalog);
            super::logistics::save_regulator(t, &mut e);
            took
        }
        _ => 0,
    };
    if took > 0 && real {
        bridge::save(game, at, &before, &e);
    }
    Some(took)
}

/// `tubeItemEnter` in state 2: what the machine at `at` sent comes back, to wait in its buffer.
fn bounce(game: &mut Game, at: [i32; 3], item: &BufferedItem, state: i32, real: bool) -> u32 {
    if state != TUBE_STATE_BOUNCE {
        return 0;
    }
    let Some(before) = bridge::copy(game, at) else {
        return 0;
    };
    if real {
        let mut e = before.clone();
        if before.id == "rustpower_2:sorting_machine" {
            let back = opposite(facing(game, at));
            let mut t = super::logistics::load_sorter(&e, back, super::power::volts(&e));
            let mut later = |_: &BufferedItem| false;
            let (stack, color) = (item.item.clone(), item.color);
            if !t.tube_item_enter(back, state, stack, color, &PlainCatalog, &mut later) {
                return 0;
            }
            super::logistics::save_sorter(&t, &mut e);
        } else {
            let mut saved = super::movers::Saved::load(&e);
            saved.buffer.add_bounce(item.clone());
            let mut flags = MachineFlags::from_bits(saved.flags);
            flags.active = true;
            saved.flags = flags.to_bits();
            saved.sched = Some(5);
            saved.store(&mut e);
        }
        bridge::save(game, at, &before, &e);
    }
    item.item.count
}

/// What the side `d` of the tube at `at` is joined to.
enum Link {
    Tube,
    /// A machine or a container.
    End,
}

/// `TubeLib.getConnections`, for one side.
fn link(game: &Game, at: [i32; 3], d: Direction) -> Option<Link> {
    let (_, mine) = class(game, at)?;
    if !open(game, at, d) {
        return None;
    }
    let next = offset(at, d);
    if let Some((_, theirs)) = class(game, next) {
        let joined = joins::compatible(mine, theirs) && open(game, next, opposite(d));
        return joined.then_some(Link::Tube);
    }
    if !joins::compatible(mine, joins::PLAIN) {
        return None;
    }
    let block = game.native_block(next);
    let state = |key: &str| game.native_block_property(next, key);
    let joined = joins::joins(mine, &block, opposite(d), state)
        .unwrap_or_else(|| slots(game, next, opposite(d)).is_some());
    joined.then_some(Link::End)
}

type Slots = Vec<Option<super::super::ItemStack>>;

/// The slots of the container at `at` that its side `side` reaches.
fn slots(game: &Game, at: [i32; 3], side: Direction) -> Option<Slots> {
    let slots = game.native_container_slots(game.dim.id(), at, face(side))?;
    Some(slots.into_iter().map(|s| s.stack).collect())
}

/// `MachineLib.canAddToInventory`: whether the container at `at` takes any of `item`.
fn fits(game: &mut Game, at: [i32; 3], side: Direction, item: &rp2::ItemStack) -> bool {
    let Some(slots) = slots(game, at, side) else {
        return false;
    };
    let most = game.native_max_stack_size(&item.item_id).unwrap_or(64);
    let one = super::super::ItemStack {
        count: 1,
        ..bridge::engine_stack(item)
    };
    let room = slots.iter().any(|slot| match slot {
        Some(s) if s.count > 0 => s.count < most && s.same_item_same_components(&one),
        _ => true,
    });
    let block = game.native_block(at);
    if !room || rp2::tubes::ends::takes_anything(&block) {
        return room;
    }
    if let Some(answer) = rp2::tubes::ends::takes(&block, &item.item_id) {
        return answer;
    }
    // A furnace, a brewing stand or a mod's machine has its own rules, which only putting one
    // in tells; then it is as it was.
    let key = (at[0], at[1], at[2]);
    let Some(was) = game.world.block_entities.get(&key).cloned() else {
        return false;
    };
    let taken = game.native_insert_item(at, face(side), one).is_none();
    if taken {
        game.world.block_entities.insert(key, was);
    }
    taken
}

/// `TubeLib.findRoute`: the side out of `sides` of `from` that leads `item` to what takes it.
fn way(
    game: &mut Game,
    from: [i32; 3],
    sides: u8,
    first: u8,
    parcel: &Parcel,
    mode: u8,
) -> Option<u8> {
    let item = &parcel.item;
    let color = tag_to_color(item.color);
    route::find(from, sides, first, |at, n| {
        let d = Direction::ALL[usize::from(n)];
        let next = offset(at, d);
        // The first step out of a machine has no tube to start from.
        let link = if class(game, at).is_some() {
            link(game, at, d)?
        } else {
            let (_, theirs) = class(game, next)?;
            let joined = open(game, next, opposite(d)) && joins::compatible(joins::PLAIN, theirs);
            joined.then_some(Link::Tube)?
        };
        let beyond = match link {
            Link::Tube => {
                let block = game.native_block(next);
                let paint = class(game, next)?.0;
                if block != "rustpower_2:accelerator" && !joins::lets_in(paint, color) {
                    return None;
                }
                Beyond::Tube(weight(&block)?)
            }
            Link::End => {
                let side = opposite(d);
                let takes = match enter(game, next, side, parcel, i32::from(mode), false) {
                    Some(n) => n > 0,
                    None if mode == MODE_RETRIEVE || parcel.priority > 0 => false,
                    None => fits(game, next, side, &item.item),
                };
                takes.then_some(Beyond::Takes(0))?
            }
        };
        Some((next, beyond))
    })
}

/// `TubeLib.addToTubeRoute`: `item`, from the machine at `from`, goes into the tube at `entry`
/// when the network has a place for it. What did not go stays in `item`.
pub fn send(game: &mut Game, from: [i32; 3], entry: [i32; 3], item: &mut BufferedItem) {
    let Some(n) = side_to(from, entry) else {
        return;
    };
    let parcel = Parcel {
        item: item.clone(),
        priority: 0,
    };
    if way(game, from, 1 << n, n, &parcel, MODE_NORMAL).is_some()
        && start(game, from, entry, item, 0)
    {
        item.item.count = 0;
    }
}

/// The number of the side of `from` that `to` is beside.
fn side_to(from: [i32; 3], to: [i32; 3]) -> Option<u8> {
    (0..6).find(|&n| offset(from, Direction::ALL[usize::from(n)]) == to)
}

/// Puts `item` from the machine at `from` into the tube at `entry` without asking where it can
/// go, for the managers of `priority` or more only unless that is 0. Whether it went.
pub fn start(
    game: &mut Game,
    from: [i32; 3],
    entry: [i32; 3],
    item: &BufferedItem,
    priority: u32,
) -> bool {
    let Some(n) = side_to(from, entry) else {
        return false;
    };
    let mut ti = TubeItem::new(n ^ 1, item.item.clone());
    ti.color = tag_to_color(item.color);
    ti.priority = priority as i32;
    put(game, entry, ti)
}

/// `item`, just taken out of the container across side `side` of the tube at `at`, starts on its
/// way to the retriever that asked for it. Whether that tube could take it.
pub fn retrieve(game: &mut Game, at: [i32; 3], side: Direction, item: rp2::ItemStack) -> bool {
    let block = game.native_block(at);
    if weight(&block).is_none() || block == "rustpower_2:accelerator" {
        return false;
    }
    let side = Direction::ALL.iter().position(|&d| d == side).unwrap_or(0);
    let mut ti = TubeItem::new(side as u8, item);
    ti.mode = MODE_RETRIEVE;
    put(game, at, ti)
}

fn read(nbt: &Nbt) -> Option<Load> {
    match nbt.get(&LOAD.into()) {
        Some(Tag::String(s)) if !s.0.is_empty() => Load::read(&String::from_utf16_lossy(&s.0)),
        _ => None,
    }
}

fn write(nbt: &mut Nbt, load: &Load) {
    if load.contents.is_empty() {
        nbt.remove(&LOAD.into());
    } else {
        nbt.insert(LOAD.into(), bridge::string(&load.text()));
    }
}

/// `TubeFlow.add` for the tube at `at`; false when it cannot be reached.
fn put(game: &mut Game, at: [i32; 3], ti: TubeItem) -> bool {
    let now = game.world.game_time;
    let put = game.native_with_mod_block_entity(at, |e| {
        let mut load = match read(&e.nbt) {
            Some(load) => load,
            // Something is there that this version cannot read: it stays.
            None if e.nbt.contains_key(&LOAD.into()) => return false,
            None => Load::default(),
        };
        if load.contents.is_empty() {
            load.at = now;
        }
        load.contents.push(TubeItem {
            progress: 0,
            scheduled: false,
            ..ti
        });
        write(&mut e.nbt, &load);
        true
    });
    let put = put == Some(true);
    if put {
        game.native_block_entity_sync(at);
    }
    put
}

/// What the tube at `pos` finds around it.
struct Around<'a, 'b> {
    game: &'a mut Game<'b>,
    pos: [i32; 3],
}

impl Around<'_, '_> {
    fn across(&self, ti: &TubeItem) -> ([i32; 3], Direction) {
        let d = Direction::ALL[usize::from(ti.side)];
        (offset(self.pos, d), opposite(d))
    }
}

fn parcel(ti: &TubeItem) -> Parcel {
    Parcel {
        item: BufferedItem {
            item: ti.item.clone(),
            color: color_to_tag(ti.color),
        },
        priority: ti.priority.max(0) as u32,
    }
}

impl FlowContext for Around<'_, '_> {
    fn find_route(&mut self, ti: &TubeItem, sides: u8, mode: u8, last_dir: u8) -> i32 {
        way(self.game, self.pos, sides, last_dir, &parcel(ti), mode).map_or(-1, i32::from)
    }

    fn pass_to_tube(&mut self, ti: &mut TubeItem) -> bool {
        let (next, side) = self.across(ti);
        if class(self.game, next).is_some() {
            let mut ti = ti.clone();
            ti.side ^= 1;
            return put(self.game, next, ti);
        }
        let state = i32::from(ti.mode);
        let took = enter(self.game, next, side, &parcel(ti), state, true);
        ti.item.count -= took.unwrap_or(0).min(ti.item.count);
        ti.item.count == 0
    }

    fn add_to_inventory(&mut self, ti: &mut TubeItem) -> bool {
        let (next, side) = self.across(ti);
        let block = self.game.native_block(next);
        if is_inline(&block) || sends_from(&block, facing(self.game, next), side) {
            return false;
        }
        let stack = bridge::engine_stack(&ti.item);
        let left = self.game.native_insert_item(next, face(side), stack);
        ti.item.count = left.map_or(0, |s| s.count);
        ti.item.count == 0
    }

    fn eject(&mut self, item: rp2::ItemStack) {
        self.game
            .pop_resource(self.pos, bridge::engine_stack(&item));
    }
}

/// Moves on what the tube at `pos` holds. An accelerator's `power` speeds up what leaves it for
/// a magtube.
pub fn tick(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    power: Option<&mut BluePowerConductor>,
) {
    let Some(mut load) = read(&entity.nbt) else {
        return;
    };
    let due = load.due();
    if due {
        let mut cons = 0;
        for (n, d) in Direction::ALL.into_iter().enumerate() {
            if link(game, pos, d).is_some() {
                cons |= 1 << n;
            }
        }
        let turn = match entity.nbt.get(&TURN.into()) {
            Some(Tag::Int(n)) => (*n).clamp(0, 5) as u8,
            _ => 0,
        };
        let mut tube = Tube {
            contents: std::mem::take(&mut load.contents),
            last_dir: turn,
            ..Tube::default()
        };
        if let Some(power) = power {
            let done = accelerate(game, pos, &mut tube.contents, power);
            tube.settle(done, cons, &mut Around { game, pos });
        } else {
            tube.update(cons, &mut Around { game, pos });
        }
        load.contents = tube.contents;
        if tube.last_dir != turn {
            let turn = Tag::Int(i32::from(tube.last_dir));
            entity.nbt.insert(TURN.into(), turn);
        }
    } else {
        load.advance();
    }
    load.at = game.world.game_time;
    write(&mut entity.nbt, &load);
    if due {
        game.native_block_entity_sync(pos);
    }
}

/// Shows the accelerator at `pos` as charged or not, with an arm to what is at each end.
pub fn arms(game: &mut Game, pos: [i32; 3], charged: bool) {
    let axis = facing(game, pos);
    for (end, d) in [("front", axis), ("back", opposite(axis))] {
        let next = offset(pos, d);
        let block = game.native_block(next);
        let state = |key: &str| game.native_block_property(next, key);
        let arm = joins::arm(&block, opposite(d), state);
        game.native_set_block_property(pos, end, arm);
    }
    game.native_set_block_property(pos, "charged", if charged { "true" } else { "false" });
}

/// `TileAccel`'s flow: straight through, and what has come to the end.
fn accelerate(
    game: &Game,
    pos: [i32; 3],
    contents: &mut Vec<TubeItem>,
    power: &mut BluePowerConductor,
) -> Vec<TubeItem> {
    let axis = facing(game, pos);
    let n = Direction::ALL.iter().position(|&d| d == axis).unwrap_or(2);
    let beside = |d: Direction| class(game, offset(pos, d)).map(|c| i32::from(c.1));
    let mut accelerator = Accelerator::new(n as u8);
    accelerator.recache(beside(axis), beside(opposite(axis)));
    accelerator.cond.vcap = power.voltage;
    accelerator.contents = std::mem::take(contents);
    let done = accelerator.tick(0);
    *contents = accelerator.contents;
    for ti in contents.iter() {
        if ti.scheduled && ti.progress == 0 && ti.power == ACCEL_CAPSULE_POWER {
            power.draw_power(ACCEL_POWER_PER_ITEM * f64::from(ti.item.count));
        }
    }
    done
}

/// What clients need of a tube or accelerator to draw what is inside. An empty one says so, for
/// the client's copy only ever gains keys.
pub fn sent(entity: &Entity) -> Option<Nbt> {
    weight(&entity.id)?;
    let mut load = read(&entity.nbt).unwrap_or_default();
    load.contents.truncate(SHOWN);
    let mut tag = Nbt::default();
    tag.insert(LOAD.into(), bridge::string(&load.text()));
    Some(tag)
}

/// Draws what is inside a tube (`TileTubeRenderer`): the item, in a box of its tag's colour.
pub fn draw(game: &Game, entity: &Entity, draw: &mut Draw) {
    if weight(&entity.id).is_none() {
        return;
    }
    let Some(load) = read(&entity.nbt) else {
        return;
    };
    let after = (draw.game_time - load.at) as f32 + draw.partial;
    for ti in &load.contents {
        let Some(&d) = Direction::ALL.get(usize::from(ti.side)) else {
            continue;
        };
        let out = Load::out(ti, after);
        let at = offset([0; 3], d).map(|c| c as f32 * out);
        draw.push();
        draw.translate(at);
        draw.push();
        // The ground pose lifts an item by two texels and a block by three.
        draw.translate([0.5, 0.5 - 2.5 / 16.0, 0.5]);
        let stack = bridge::engine_stack(&ti.item);
        game.native_draw_item(draw, &stack, DisplayContext::Ground, None, 0);
        draw.pop();
        if let Some(&tint) = usize::from(ti.color)
            .checked_sub(1)
            .and_then(|i| rp2::machine::filter::PAINT_COLORS.get(i))
        {
            capsule(game, draw, tint);
        }
        draw.pop();
    }
}

fn capsule(game: &Game, draw: &mut Draw, tint: u32) {
    const A: f32 = 0.26;
    const B: f32 = 0.74;
    let uv = [A * 16.0, A * 16.0, B * 16.0, B * 16.0];
    // Top left, bottom left, bottom right and top right of each face, seen from outside.
    let faces = [
        [[A, B, A], [A, B, B], [B, B, B], [B, B, A]],
        [[A, A, B], [A, A, A], [B, A, A], [B, A, B]],
        [[B, B, A], [B, A, A], [A, A, A], [A, B, A]],
        [[A, B, B], [A, A, B], [B, A, B], [B, B, B]],
        [[A, B, A], [A, A, A], [A, A, B], [A, B, B]],
        [[B, B, B], [B, A, B], [B, A, A], [B, B, A]],
    ];
    for face in faces {
        game.native_draw_quad(draw, CAPSULE, face, uv, tint);
    }
}

/// The blocks beside the network at `entry`, closest first: where a retriever can look.
pub fn ends(game: &Game, from: [i32; 3], entry: [i32; 3]) -> Vec<([i32; 3], Direction)> {
    let mut queue = std::collections::VecDeque::from([entry]);
    let mut seen = HashSet::from([from, entry]);
    let mut out = Vec::new();
    let mut tubes = 0;
    while let Some(at) = queue.pop_front() {
        tubes += 1;
        let mine = class(game, at).map_or(joins::PLAIN, |c| c.1);
        for d in Direction::ALL {
            let next = offset(at, d);
            let theirs = class(game, next).map(|c| c.1);
            if !open(game, at, d)
                || !open(game, next, opposite(d))
                || !joins::compatible(mine, theirs.unwrap_or(joins::PLAIN))
                || !seen.insert(next)
            {
                continue;
            }
            if theirs.is_some() {
                if tubes < MAX_TUBES {
                    queue.push_back(next);
                }
            } else {
                out.push((next, opposite(d)));
            }
        }
    }
    out
}
