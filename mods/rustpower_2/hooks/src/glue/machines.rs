// Manager, assembler, accelerator, sortron, and the grate a pump draws or pours through.

use super::bridge;
use super::movers::{Saved, Source};
use super::power::{conductor, exchange, put_conductor, spend, volts};
use super::world::{emit, facing, flush, offset, opposite, powered, set};
use rp2::core::machine_lib::PlainCatalog;
use rp2::machine::breaker::BufferedItem;
use rp2::machines::manager::{MANAGER_POWER_PER_ITEM, MANAGER_POWER_PER_REQUEST, TileManager};
use rp2::machines::sorter::{color_to_tag, tag_to_color};
use rp2::machines::sortron::TileSortron;
use rp2::{Direction, ItemStack};
use std::collections::{HashSet, VecDeque};

use crate::Entity;
use crate::Game;

const MAX_RUN: usize = 1024;

fn same(a: &ItemStack, b: &ItemStack) -> bool {
    a.item_id == b.item_id && a.damage == b.damage
}

/// A tube bringing `item` to the manager at `pos`: how many went into the inventory in front.
/// Without `real` nothing moves.
pub fn manager_accept(
    game: &mut Game,
    pos: [i32; 3],
    item: &BufferedItem,
    priority: u32,
    real: bool,
) -> u32 {
    let Some(e) = bridge::copy(game, pos) else {
        return 0;
    };
    let t = TileManager::load(&e.items, &e.nbt, volts(&e));
    if priority > t.priority {
        return 0;
    }
    let source = Source::read(game, pos, facing(game, pos));
    let color = tag_to_color(item.color);
    let n = t.takes(&item.item, color, &source.before, &PlainCatalog);
    if !real {
        return if source.found { n } else { 0 };
    }
    insert(game, &source, &item.item, n)
}

/// Puts `n` of `item` into the container `to`; how many went in.
fn insert(game: &mut Game, to: &Source, item: &ItemStack, n: u32) -> u32 {
    if n == 0 || !to.found {
        return 0;
    }
    let mut add = item.clone();
    add.count = n;
    let left = game.native_insert_item(to.pos, to.face, bridge::engine_stack(&add));
    n - left.map_or(0, |s| s.count).min(n)
}

/// Keeps the inventory in front as the template says: the excess leaves through the back, and
/// managers of a lower priority on that network are asked for what is short.
pub fn manager(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut own = conductor(&entity.nbt, 4.0);
    exchange(game, pos, &mut own);
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let back = opposite(front);
    let mut t = TileManager::load(&e.items, &e.nbt, own.voltage);
    if t.tick(&mut |buffer| flush(game, pos, back, buffer)) {
        let source = Source::read(game, pos, front);
        let mut inv = source.before.clone();
        let wants = t.scan(source.found.then_some(&mut inv[..]), &PlainCatalog);
        source.apply(game, &inv);
        for want in &wants {
            if request(game, pos, back, &t, want) {
                own.draw_power(MANAGER_POWER_PER_REQUEST);
                t.scheduled_tick = Some(20);
            }
        }
        emit(game, pos, t.flags.powered);
    }
    if t.power_drawn > 0.0 {
        own.draw_power(t.power_drawn);
    }
    t.save(&mut e.nbt);
    bridge::store(game, &before, &e, entity);
    put_conductor(&mut entity.nbt, &own);
}

/// `doRequest`: the closest manager that gives up `want` sends it here through the tubes.
fn request(
    game: &mut Game,
    pos: [i32; 3],
    back: Direction,
    t: &TileManager,
    want: &ItemStack,
) -> bool {
    let entry = offset(pos, back);
    if super::tubes::weight(&game.native_block(entry)).is_none() {
        return false;
    }
    for (at, side) in super::tubes::ends(game, pos, entry) {
        if game.native_block(at) != "rustpower_2:manager" {
            continue;
        }
        let front = facing(game, at);
        if side != opposite(front) {
            continue;
        }
        let Some(e) = bridge::copy(game, at) else {
            continue;
        };
        let other = TileManager::load(&e.items, &e.nbt, volts(&e));
        let from = Source::read(game, at, front);
        let mut inv = from.before.clone();
        let slot = other.supplies(want, t.color, t.priority, &inv, &PlainCatalog);
        let Some(held) = slot.and_then(|i| inv[i].as_mut()) else {
            continue;
        };
        let moved = want.count.min(held.count);
        let mut item = held.clone();
        item.count = moved;
        let item = BufferedItem {
            item,
            color: color_to_tag(other.color),
        };
        // It goes to the one that asked, past every chest on the way. That one is ticking now, so
        // no search would find it; the network has just been seen to lead there.
        if !super::tubes::start(game, at, offset(at, side), &item, t.priority) {
            return false;
        }
        held.count -= moved;
        from.apply(game, &inv);
        spend(game, at, f64::from(MANAGER_POWER_PER_ITEM * moved));
        return moved > 0;
    }
    false
}

/// On each redstone pulse places the block matching the selected template from storage
/// (slots 16..34) ahead, then moves to the next template not skipped.
pub fn assembler(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let on = powered(game, pos);
    let was = e.nbt.get("powered").is_some_and(|v| v == "1");
    e.nbt
        .insert("powered".into(), if on { "1" } else { "0" }.into());
    let number = |key: &str| e.nbt.get(key).and_then(|v| v.parse::<u32>().ok());
    let mode = number("mode").unwrap_or(0);
    if e.items.len() < 34 {
        bridge::store(game, &before, &e, entity);
        return;
    }
    if mode != 0 {
        // Bundled cable: the lowest channel to come on places its own template.
        let lines = super::computer::bundled(game, pos);
        let active = number("channel").unwrap_or(0) != 0;
        if lines != 0 && !active {
            assemble(game, pos, &mut e, lines.trailing_zeros() as usize);
        }
        e.nbt
            .insert("channel".into(), u8::from(lines != 0).to_string());
    } else if on && !was {
        let select = number("select").unwrap_or(0) as usize & 15;
        // The next template not skipped, or the first.
        let skip = number("skip").unwrap_or(0xFFFE);
        assemble(game, pos, &mut e, select);
        let next = (1..=16)
            .map(|n| (select + n) & 15)
            .find(|&i| i == 0 || skip >> i & 1 == 0);
        e.nbt.insert("select".into(), next.unwrap_or(0).to_string());
    }
    bridge::store(game, &before, &e, entity);
}

/// Places the stored block matching template `slot` ahead.
fn assemble(game: &mut Game, pos: [i32; 3], e: &mut rp2::ModBlockEntity, slot: usize) {
    let matching = e.items[slot]
        .as_ref()
        .and_then(|t| (16..34).find(|&i| e.items[i].as_ref().is_some_and(|s| same(s, t))));
    let Some(i) = matching else {
        return;
    };
    let ahead = offset(pos, facing(game, pos));
    let id = e.items[i].as_ref().map(|s| s.item_id.clone());
    let air = super::world::is_air(&game.native_block(ahead));
    if air && id.is_some_and(|id| set(game, ahead, &id)) {
        if let Some(s) = e.items[i].as_mut() {
            s.count -= 1;
        }
        if e.items[i].as_ref().is_some_and(|s| s.count == 0) {
            e.items[i] = None;
        }
    }
}

/// The accelerator holds charge, and what passes it for a magtube draws on that.
pub fn accelerator(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut own = conductor(&entity.nbt, 4.0);
    exchange(game, pos, &mut own);
    super::tubes::tick(game, pos, entity, Some(&mut own));
    super::tubes::arms(
        game,
        pos,
        own.voltage >= rp2::machine::magtube::ACCEL_MIN_VOLTAGE,
    );
    put_conductor(&mut entity.nbt, &own);
}

/// The sortron of `e`, whose back is `back`, and what else its entity keeps.
pub(super) fn load_sortron(e: &rp2::ModBlockEntity, back: Direction) -> (TileSortron, Saved) {
    let mut t = TileSortron::new(back);
    t.read_nbt(&e.nbt);
    t.rotation = back;
    t.voltage = volts(e);
    t.power_drawn = 0.0;
    let mut saved = Saved::load(e);
    t.buffer = std::mem::take(&mut saved.buffer);
    (t, saved)
}

pub(super) fn save_sortron(t: TileSortron, saved: Saved, e: &mut rp2::ModBlockEntity) {
    t.write_nbt(&mut e.nbt);
    let buffer = t.buffer;
    Saved { buffer, ..saved }.store(e);
}

/// The sortron runs the command its Redbus registers hold against the inventory in front.
pub fn sortron(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut own = conductor(&entity.nbt, 4.0);
    exchange(game, pos, &mut own);
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let back = opposite(front);
    let (mut t, saved) = load_sortron(&e, back);
    t.voltage = own.voltage;
    if t.cmd_delay > 0 {
        t.cmd_delay -= 1;
    } else if t.command != 0 {
        let source = Source::read(game, pos, front);
        let mut inv = source.before.clone();
        let connected = !inv.is_empty();
        t.process_command(connected.then_some(&mut inv[..]), &PlainCatalog);
        source.apply(game, &inv);
    }
    if t.power_drawn > 0.0 {
        own.draw_power(t.power_drawn);
    }
    if !t.buffer.plugged || game.game_time() % 10 == 0 {
        flush(game, pos, back, &mut t.buffer);
    }
    save_sortron(t, saved, &mut e);
    bridge::store(game, &before, &e, entity);
    put_conductor(&mut entity.nbt, &own);
}

fn is_source(game: &Game, at: [i32; 3], liquid: &str) -> bool {
    game.native_block(at) == liquid
        && game.native_block_property(at, "level").as_deref() == Some("0")
}

/// The body of liquid on the grate's working sides, nearest first.
fn body(game: &Game, grate: [i32; 3], liquid: &str) -> Vec<[i32; 3]> {
    let pipe_side = facing(game, grate);
    let mut queue: VecDeque<[i32; 3]> = Direction::ALL
        .iter()
        .filter(|&&d| d != pipe_side)
        .map(|&d| offset(grate, d))
        .collect();
    let mut seen = HashSet::from([grate]);
    let mut out = Vec::new();
    while let Some(at) = queue.pop_front() {
        if out.len() >= MAX_RUN || !seen.insert(at) || game.native_block(at) != liquid {
            continue;
        }
        out.push(at);
        queue.extend(Direction::ALL.map(|d| offset(at, d)));
    }
    out
}

/// Suction: takes the farthest source of the body the grate touches, top layers first; `of` only,
/// if it holds some of that already.
pub fn grate_suck(game: &mut Game, grate: [i32; 3], of: Option<&str>) -> Option<&'static str> {
    for liquid in ["minecraft:water", "minecraft:lava"] {
        if of.is_some_and(|of| of != liquid) {
            continue;
        }
        let cells = body(game, grate, liquid);
        let pick = cells
            .iter()
            .copied()
            .filter(|&at| is_source(game, at, liquid))
            // `max_by_key` keeps the last, so the farthest of the highest.
            .max_by_key(|at| at[1]);
        if let Some(at) = pick {
            set(game, at, "minecraft:air");
            return Some(liquid);
        }
    }
    None
}

/// Pressure: pours one source into the lowest open cell by the grate or the liquid it feeds.
pub fn grate_pour(game: &mut Game, grate: [i32; 3], liquid: &str) -> bool {
    let pipe_side = facing(game, grate);
    let mut cells: Vec<[i32; 3]> = Direction::ALL
        .iter()
        .filter(|&&d| d != pipe_side)
        .map(|&d| offset(grate, d))
        .collect();
    for at in body(game, grate, liquid) {
        cells.extend(Direction::ALL.map(|d| offset(at, d)));
        cells.push(at);
    }
    let open = cells
        .into_iter()
        .filter(|&at| {
            let block = game.native_block(at);
            super::world::is_air(&block) || (block == liquid && !is_source(game, at, liquid))
        })
        .min_by_key(|at| at[1]);
    open.is_some_and(|at| set(game, at, liquid))
}
