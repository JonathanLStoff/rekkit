// Liquids in pipes, grates and pumps (`TilePipe`, `TileGrate`, `TilePump`, `PipeLib`): each holds
// up to a block of one, which moves on every tick to where the pressure is no higher.

use super::rp2;
use super::world::{facing, offset, opposite};
use rp2::Direction;
use rp2::fluid::liquid::{self, BLOCK, GRATE_EVERY, GRATE_PRESSURE};
use rp2::fluid::pump::TilePump;
use rp2::machine::pipe::{FluidBuffer, average_pressure, flow};

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;
type Nbt = horizon_world::nbt::Compound;
type Tag = horizon_world::nbt::Tag;

/// What a pipe or grate holds, and a pump at its intake and outlet.
const HELD: &str = "held";
const INTAKE: &str = "inb";
const OUTLET: &str = "outb";
const PRESSURE: &str = "pressure";
/// Set while a pump is at a stroke.
const PUMPING: &str = "pumping";
const PUMP_PRESSURE: i32 = 1000;

pub fn read(nbt: &Nbt, key: &str) -> FluidBuffer {
    match nbt.get(&key.into()) {
        Some(Tag::String(s)) => FluidBuffer::read(&String::from_utf16_lossy(&s.0)),
        _ => FluidBuffer::default(),
    }
}

fn write(nbt: &mut Nbt, key: &str, held: &FluidBuffer) {
    if (held.level, held.delta) == (0, 0) {
        nbt.remove(&key.into());
    } else {
        nbt.insert(key.into(), Tag::String(held.text().as_str().into()));
    }
}

fn number(nbt: &Nbt, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(n)) => *n,
        _ => 0,
    }
}

fn put(nbt: &mut Nbt, key: &str, value: i32) {
    if number(nbt, key) != value {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// What the block at `pos` opens to a pipe on its side `side`: the buffer there and its pressure.
fn opening(game: &mut Game, pos: [i32; 3], side: Direction) -> Option<(&'static str, i32)> {
    let block = game.native_block(pos);
    let (key, from, sign) = match block.as_str() {
        "rustpower_2:pipe" => (HELD, PRESSURE, 1),
        "rustpower_2:grate" if facing(game, pos) == side => (HELD, PRESSURE, 1),
        "rustpower_2:pump" => {
            let intake = facing(game, pos);
            if side == intake {
                (INTAKE, PUMPING, -PUMP_PRESSURE)
            } else if side == opposite(intake) {
                (OUTLET, PUMPING, PUMP_PRESSURE)
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let held = game.native_with_mod_block_entity(pos, |e| number(&e.nbt, from))?;
    Some((key, sign * held))
}

/// The pressure in the pipe or grate at `pos`; None for any other block.
pub fn pressure(game: &mut Game, pos: [i32; 3]) -> Option<i32> {
    let block = game.native_block(pos);
    matches!(block.as_str(), "rustpower_2:pipe" | "rustpower_2:grate")
        .then(|| game.native_with_mod_block_entity(pos, |e| number(&e.nbt, PRESSURE)))
        .flatten()
}

/// Moves what `held` of the block at `pos` has over at `pressure` out of its side `d`.
fn pass(game: &mut Game, pos: [i32; 3], d: Direction, pressure: i32, held: &mut FluidBuffer) {
    let (next, now) = (offset(pos, d), game.world.game_time);
    let Some((key, theirs)) = opening(game, next, opposite(d)) else {
        return;
    };
    game.native_with_mod_block_entity(next, |e| {
        let mut other = read(&e.nbt, key);
        if flow((pressure, held), (theirs, &mut other), now) {
            write(&mut e.nbt, key, &other);
        }
    });
}

/// A pipe joined on `sides`: its pressure, then what it holds. Gives what clients see of that.
pub fn pipe(game: &mut Game, pos: [i32; 3], entity: &mut Entity, sides: &[Direction]) -> i32 {
    let around: Vec<Option<i32>> = sides
        .iter()
        .map(|&d| opening(game, offset(pos, d), opposite(d)).map(|o| o.1))
        .collect();
    let pressure = average_pressure(&around);
    put(&mut entity.nbt, PRESSURE, pressure);
    let mut held = read(&entity.nbt, HELD);
    let level = held.get_level(game.world.game_time);
    let shown = liquid::shown(held.fluid_type, level);
    for &d in sides {
        pass(game, pos, d, pressure, &mut held);
    }
    write(&mut entity.nbt, HELD, &held);
    shown
}

/// The grate: under suction it takes liquid from the world, under pressure it pours it out.
pub fn grate(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    use super::machines::{grate_pour, grate_suck};
    let (plate, now) = (facing(game, pos), game.world.game_time);
    let mut held = read(&entity.nbt, HELD);
    held.get_level(now);
    if let Some((_, p)) = opening(game, offset(pos, plate), opposite(plate)) {
        put(&mut entity.nbt, PRESSURE, p - p.signum());
    }
    let pressure = number(&entity.nbt, PRESSURE);
    if now % GRATE_EVERY == 0 {
        if pressure < -GRATE_PRESSURE && held.level < BLOCK {
            let of = liquid::block(held.fluid_type);
            if let Some(taken) = grate_suck(game, pos, of) {
                held.add_level(liquid::number(taken), BLOCK);
            }
        } else if pressure > GRATE_PRESSURE && held.level >= BLOCK {
            let poured = liquid::block(held.fluid_type).filter(|of| grate_pour(game, pos, of));
            if poured.is_some() {
                held.add_level(held.fluid_type, -BLOCK);
            }
        }
    }
    pass(game, pos, plate, pressure, &mut held);
    write(&mut entity.nbt, HELD, &held);
}

/// Fills in what the pump `t` holds and lets its outlet and intake flow, before its stroke.
pub fn into_pump(game: &mut Game, pos: [i32; 3], entity: &Entity, t: &mut TilePump) {
    let now = game.world.game_time;
    let intake = facing(game, pos);
    let push = if t.active { PUMP_PRESSURE } else { 0 };
    for (key, d, pressure) in [(INTAKE, intake, -push), (OUTLET, opposite(intake), push)] {
        let mut held = read(&entity.nbt, key);
        held.get_level(now);
        pass(game, pos, d, pressure, &mut held);
        *(if key == INTAKE {
            &mut t.inbuf
        } else {
            &mut t.outbuf
        }) = held;
    }
}

pub fn out_of_pump(entity: &mut Entity, t: &TilePump) {
    write(&mut entity.nbt, INTAKE, &t.inbuf);
    write(&mut entity.nbt, OUTLET, &t.outbuf);
}
