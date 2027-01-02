use crate::options;
use mod_api::*;
use power_converters::{FABRICATOR_UNITS, Kind, cost_eu};
use rekkit_core::eu::Buffer;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::Game;
use rekkit_hooks::eu_machine::{self, load, store};

pub fn register(r: &mut dyn Registrar) {
    for (kind, fluid) in [
        (Kind::OilFabricator, "buildrust:oil"),
        (Kind::LavaFabricator, "minecraft:lava"),
    ] {
        let name = kind.name();
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, Fabricator { kind, fluid }) {
            log::error!("power_converters:{name}: {error:?}");
        }
        eu_machine::joins(r, &entity, eu_machine::everywhere, |_, _| {});
    }
}

struct Fabricator {
    kind: Kind,
    fluid: &'static str,
}

fn make(game: &mut Game, pos: [i32; 3], fluid: &str, cost: i32, energy: &mut i32) {
    for side in Side::ALL {
        let units = *energy / cost;
        if units <= 0 {
            break;
        }
        let [x, y, z] = side.offset();
        let there = [pos[0] + x, pos[1] + y, pos[2] + z];
        let taken = game.fill_fluid(
            there,
            rekkit_hooks::game::face(side.opposite()),
            fluid,
            units as u32,
            true,
        );
        *energy -= taken as i32 * cost;
    }
}

#[mod_api::horizon_part]
impl BlockPart for Fabricator {}

#[mod_api::horizon_part]
impl BlockEntityPart for Fabricator {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let cost = cost_eu(self.kind, &options::get());
        let mut nbt = Compound::default();
        store(&mut nbt, &Buffer::new(0, FABRICATOR_UNITS * cost, i32::MAX));
        Some(nbt)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let cost = cost_eu(self.kind, &options::get());
        let capacity = FABRICATOR_UNITS * cost;
        let pos = event.pos;
        let seen = load(&event.entity.nbt);
        let start = seen.energy.clamp(0, capacity);
        let mut energy = start;
        if game.native_neighbor_signal(pos) <= 0 && energy >= cost {
            make(&mut game, pos, self.fluid, cost, &mut energy);
        }
        let mut live = load(&event.entity.nbt);
        live.capacity = capacity;
        live.max_in = i32::MAX;
        live.energy = (live.energy + energy - start).clamp(0, capacity);
        store(&mut event.entity.nbt, &live);
    }
}
