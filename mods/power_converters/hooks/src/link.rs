use crate::{look, options};
use mod_api::*;
use power_converters::{Kind, LINK_EU, Settings, eu_for, offered_mj};
use rekkit_core::eu::Buffer;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::Game;
use rekkit_hooks::eu;
use rekkit_hooks::eu_machine::{self, load, store};
use rekkit_hooks::power;

pub fn register(r: &mut dyn Registrar) {
    let name = Kind::EnergyLink.name();
    let entity = r.block_entity_type(name).blocks(&[name]).build();
    if let Err(error) = r.block_entity_part(&entity, Link) {
        log::error!("power_converters:{name}: {error:?}");
    }
    eu_machine::joins(r, &entity, eu_machine::everywhere, |_, _| {});
}

struct Link;

fn joined(game: &mut Game, pos: [i32; 3], side: Side) -> bool {
    let [x, y, z] = side.offset();
    let there = [pos[0] + x, pos[1] + y, pos[2] + z];
    power::receiver(game, pos, side).is_some()
        || power::conduit(game, pos, side).is_some()
        || eu::tile(game, there, side.opposite()).is_some()
}

fn push(game: &mut Game, pos: [i32; 3], settings: &Settings, energy: &mut i32) {
    for side in Side::ALL {
        let offered = offered_mj(*energy, settings);
        if offered <= 0.0 {
            break;
        }
        let spent = if let Some(receiver) = power::receiver(game, pos, side) {
            let store = receiver.store(game.host);
            if store.min_in > offered {
                continue;
            }
            let room = (store.capacity - store.stored).max(0.0);
            let mj = store.max_in.min(offered).min(room);
            if mj <= 0.0 {
                continue;
            }
            receiver.receive(game.host, mj);
            mj
        } else if let Some(conduit) = power::conduit(game, pos, side) {
            let mj = conduit.asked(game.host).min(offered);
            if mj <= 0.0 {
                continue;
            }
            conduit.receive(game.host, mj);
            mj
        } else {
            continue;
        };
        *energy -= eu_for(spent, settings).min(*energy);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Link {}

#[mod_api::horizon_part]
impl BlockEntityPart for Link {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        store(&mut nbt, &Buffer::new(0, LINK_EU, i32::MAX));
        Some(nbt)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let settings = options::get();
        let pos = event.pos;
        let mut seen = load(&event.entity.nbt);
        seen.capacity = LINK_EU;
        seen.max_in = i32::MAX;
        seen.energy = seen.energy.clamp(0, LINK_EU);
        let start = seen.energy;
        let mut energy = start;
        if game.native_neighbor_signal(pos) <= 0 {
            push(&mut game, pos, &settings, &mut energy);
        }
        if game.game_time() % 10 == 0 {
            look::connect(&mut game, pos, joined);
        }
        let mut live = load(&event.entity.nbt);
        live.capacity = LINK_EU;
        live.max_in = i32::MAX;
        live.energy = (live.energy + energy - start).clamp(0, LINK_EU);
        store(&mut event.entity.nbt, &live);
    }
}
