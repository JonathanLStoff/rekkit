//! The energy a machine holds, kept apart from its state so that the net can add to it between two
//! of the machine's ticks.

use super::explode_machine;
use ic2::Direction;
use ic2::energy::{Buffer, Injected};
use mod_api::{BlockEntityTypeKey, BlockSide, Compound, Registrar, ServerHost, Tag};
use rekkit_core::side::Direction as Side;
use rekkit_hooks::Game;
use rekkit_hooks::eu::{EU, EuTile};
use rekkit_hooks::game;

const ENERGY: &str = "energy";
const CAPACITY: &str = "eu_capacity";
const MAX_IN: &str = "eu_max_in";
const OVER: &str = "eu_over";

pub fn load(nbt: &Compound) -> Buffer {
    let int = |key: &str| match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    Buffer {
        energy: int(ENERGY),
        capacity: int(CAPACITY),
        max_in: int(MAX_IN),
        over: int(OVER),
    }
}

pub fn store(nbt: &mut Compound, buffer: &Buffer) {
    for (key, value) in [
        (ENERGY, buffer.energy),
        (CAPACITY, buffer.capacity),
        (MAX_IN, buffer.max_in),
        (OVER, buffer.over),
    ] {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// Whether the block at a place takes energy by this side of it.
pub type Takes = fn(&Game, [i32; 3], Side) -> bool;

/// A machine that takes energy by every side.
pub fn everywhere(_: &Game, _: [i32; 3], _: Side) -> bool {
    true
}

/// A generator: it only gives.
pub fn nowhere(_: &Game, _: [i32; 3], _: Side) -> bool {
    false
}

struct Machine {
    at: BlockSide,
    takes: Takes,
}

impl EuTile for Machine {
    fn takes(&self, host: &mut dyn ServerHost) -> bool {
        let side = self.at.side;
        let side = Direction::ALL
            .into_iter()
            .find(|&d| Some(game::face(d)) == side);
        let game = Game::at(host, self.at.level);
        side.is_some_and(|side| (self.takes)(&game, self.at.pos, side))
    }

    fn demand(&self, host: &mut dyn ServerHost) -> i32 {
        let mut game = Game::at(host, self.at.level);
        let seen = game.native_with_mod_block_entity(self.at.pos, |entity| load(&entity.nbt));
        seen.map_or(0, |buffer| buffer.demand())
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        let mut game = Game::at(host, self.at.level);
        let done = game.native_with_mod_block_entity(self.at.pos, |entity| {
            let mut buffer = load(&entity.nbt);
            let done = buffer.inject(packet);
            store(&mut entity.nbt, &buffer);
            done
        });
        match done {
            None => packet,
            Some(Injected::Took { left }) => left,
            Some(Injected::Explodes) => {
                explode_machine(&mut game, self.at.pos);
                0
            }
        }
    }
}

/// Joins the blocks of `kind` to the cables of any mod.
pub fn joins(r: &mut dyn Registrar, kind: &BlockEntityTypeKey, takes: Takes) {
    r.block_entity_capability(&EU, kind, move |_, at| {
        Some(Box::new(Machine { at, takes }))
    });
}
