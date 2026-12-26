// Liquids in pipes, grates and pumps (`TilePipe`, `TileGrate`, `TilePump`, `PipeLib`): each holds
// up to a block of one, which moves on every tick to where the pressure is no higher.

use super::world::{facing, offset, opposite};
use rp2::Direction;
use rp2::fluid::liquid::{self, BLOCK, GRATE_EVERY, GRATE_PRESSURE};
use rp2::fluid::pump::TilePump;
use rp2::machine::pipe::{FluidBuffer, average_pressure, flow};

use crate::{Entity, Game};
use mod_api::{
    BlockEntityTypeKey, BlockSide, Compound as Nbt, FLUIDS, FluidResource, FluidStack, Registrar,
    ResourceHandler, ServerHost, Tag, Transaction,
};

/// Most mB a pipe moves into or out of a tank or pipe of another mod in a tick.
/// shortcut: a fixed 100 mB, not the flow `flow` gives between two pipes; upgrade when that is wired through.
const FOREIGN_FLOW: i32 = 100;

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
    let (next, now) = (offset(pos, d), game.game_time());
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
    let level = held.get_level(game.game_time());
    let shown = liquid::shown(held.fluid_type, level);
    for &d in sides {
        if opening(game, offset(pos, d), opposite(d)).is_some() {
            pass(game, pos, d, pressure, &mut held);
        } else if fluids_at(game, offset(pos, d), opposite(d)) {
            trade(game, pos, d, pressure, &mut held);
        }
    }
    write(&mut entity.nbt, HELD, &held);
    shown
}

/// The grate: under suction it takes liquid from the world, under pressure it pours it out.
pub fn grate(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    use super::machines::{grate_pour, grate_suck};
    let (plate, now) = (facing(game, pos), game.game_time());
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
    let now = game.game_time();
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

/// Whether a tank or pipe of another mod on side `side` of the block at `pos` takes fluid.
pub fn fluids_at(game: &mut Game, pos: [i32; 3], side: Direction) -> bool {
    let face = rekkit_hooks::game::face(side);
    game.level
        .capability(game.host, &FLUIDS, pos, Some(face))
        .is_some_and(|tanks| tanks.size(game.host) > 0)
}

/// Moves held fluid across side `d` into or out of a tank or pipe of another mod, as the pressure
/// says; what the neighbour really takes is what leaves the buffer.
fn trade(game: &mut Game, pos: [i32; 3], d: Direction, pressure: i32, held: &mut FluidBuffer) {
    let (next, side) = (offset(pos, d), rekkit_hooks::game::face(opposite(d)));
    let level = held.get_level(game.game_time()) + held.delta;
    if pressure > 0 {
        let Some(name) = liquid::block(held.fluid_type) else {
            return;
        };
        let mb = level.clamp(0, FOREIGN_FLOW) as u32;
        if mb > 0 {
            let taken = game.fill_fluid(next, side, name, mb, true);
            held.add_level(held.fluid_type, -(taken as i32));
        }
    } else if pressure < 0 {
        let room = (BLOCK - level).min(FOREIGN_FLOW);
        if room <= 0 {
            return;
        }
        // Looked at first: what comes out of another mod's tank must be a liquid we know.
        let Some((name, _)) = game.drain_fluid(next, side, room as u32, false) else {
            return;
        };
        let number = liquid::number(&name);
        if number == 0 || (held.fluid_type != 0 && held.fluid_type != number) {
            return;
        }
        if let Some((_, came @ 1..)) = game.drain_fluid(next, side, room as u32, true) {
            held.add_level(number, came as i32);
        }
    }
}

/// The buffer of the pipe at the block `at` holds, read and written back through `f` with the
/// game tick it is folded at.
fn with_held<R>(
    host: &mut dyn ServerHost,
    at: &BlockSide,
    f: impl FnOnce(&mut FluidBuffer, i64) -> R,
) -> Option<R> {
    let mut game = Game::at(host, at.level);
    let now = game.game_time();
    game.native_with_mod_block_entity(at.pos, |e| {
        let mut held = read(&e.nbt, HELD);
        let out = f(&mut held, now);
        write(&mut e.nbt, HELD, &held);
        out
    })
}

/// The liquid number of `fluid`, 0 for one that liquid.rs does not know.
fn number_of(host: &mut dyn ServerHost, fluid: &FluidResource) -> i32 {
    fluid
        .fluid()
        .key()
        .map_or(0, |key| liquid::number(&key.id(host)))
}

/// A pipe's buffer as the tank of its block, for the tanks and pipes of other mods to fill and
/// drain. The writes go through the transaction the caller opened.
pub struct Hold(pub BlockSide);

impl ResourceHandler<FluidResource> for Hold {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        let number = with_held(host, &self.0, |h, now| {
            h.get_level(now);
            h.fluid_type
        })?;
        let key = host.fluid_key(liquid::block(number)?)?;
        Some(FluidResource::of(&FluidStack::new(key, 1)))
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        with_held(host, &self.0, |h, now| {
            (h.get_level(now) + h.delta).max(0) as u32
        })
        .unwrap_or(0)
    }

    fn capacity(&self, host: &mut dyn ServerHost, _: usize, fluid: &FluidResource) -> u32 {
        if number_of(host, fluid) == 0 {
            0
        } else {
            BLOCK as u32
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let number = number_of(host, fluid);
        if number == 0 {
            return 0;
        }
        with_held(host, &self.0, |h, now| {
            let level = h.get_level(now) + h.delta;
            if h.fluid_type != 0 && h.fluid_type != number {
                return 0;
            }
            let took = amount.min((BLOCK - level).max(0) as u32);
            if took > 0 {
                h.add_level(number, took as i32);
            }
            took
        })
        .unwrap_or(0)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let number = number_of(host, fluid);
        if number == 0 {
            return 0;
        }
        with_held(host, &self.0, |h, now| {
            let level = h.get_level(now) + h.delta;
            if h.fluid_type != number || level <= 0 {
                return 0;
            }
            let took = amount.min(level as u32);
            h.add_level(number, -(took as i32));
            took
        })
        .unwrap_or(0)
    }
}

/// Opens the pipes of `kind` to the tanks and pipes of other mods.
pub fn opens(r: &mut dyn Registrar, kind: &BlockEntityTypeKey) {
    r.block_entity_capability(&FLUIDS, kind, |_, at| {
        at.side?;
        Some(Box::new(Hold(at)))
    });
}
