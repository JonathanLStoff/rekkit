use charging_rustbench::Bench;
use mod_api::*;
use rekkit_core::eu::Injected;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::eu::{self, EU, EuTile};
use rekkit_hooks::{Game, detonation, eu_machine};

struct Joined {
    at: BlockSide,
    bench: Bench,
}

pub fn joins(r: &mut dyn Registrar, kind: &BlockEntityTypeKey, bench: Bench) {
    r.block_entity_capability(&EU, kind, move |_, at| Some(Box::new(Joined { at, bench })));
}

impl EuTile for Joined {
    fn takes(&self, _: &mut dyn ServerHost) -> bool {
        true
    }

    fn demand(&self, host: &mut dyn ServerHost) -> i32 {
        let mut game = Game::at(host, self.at.level);
        let powered = game.native_neighbor_signal(self.at.pos) > 0;
        let buffer =
            game.native_with_mod_block_entity(self.at.pos, |entity| eu_machine::load(&entity.nbt));
        buffer.map_or(0, |buffer| self.bench.demand(&buffer, powered))
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        let mut game = Game::at(host, self.at.level);
        if game.native_neighbor_signal(self.at.pos) > 0 {
            return packet;
        }
        let done = game.native_with_mod_block_entity(self.at.pos, |entity| {
            let mut buffer = eu_machine::load(&entity.nbt);
            if buffer.capacity == 0 {
                return None;
            }
            let done = buffer.inject(packet);
            eu_machine::store(&mut entity.nbt, &buffer);
            Some(done)
        });
        match done.flatten() {
            None => packet,
            Some(Injected::Took { left }) => left,
            Some(Injected::Explodes) => {
                detonation::overload(&mut game, self.at.pos);
                0
            }
        }
    }
}

pub fn send(game: &mut Game, pos: [i32; 3], packet: i32) -> i32 {
    let mut left = packet;
    for side in Side::ALL {
        if left <= 0 {
            break;
        }
        left -= eu::give(game, pos, &[side], left);
    }
    packet - left
}
