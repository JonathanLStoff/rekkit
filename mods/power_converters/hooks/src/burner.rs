use crate::{look, options, strainer};
use mod_api::*;
use power_converters::{Burner, Kind, TANK_MB};
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, eu, eu_machine, game, machine};

const ENERGY: &str = "EnergyCents";
const REFRESH_EVERY: i64 = 10;

struct Spec {
    name: &'static str,
    fluid: &'static str,
    kind: Kind,
}

const SPECS: [Spec; 2] = [
    Spec {
        name: "geothermal_mk2",
        fluid: "minecraft:lava",
        kind: Kind::GeothermalMk2,
    },
    Spec {
        name: "water_strainer",
        fluid: "minecraft:water",
        kind: Kind::WaterStrainer,
    },
];

pub fn register(r: &mut dyn Registrar) {
    for spec in &SPECS {
        let id = format!("power_converters:{}", spec.name);
        let block = r.block_key(&id);
        let entity = r.block_entity_type(spec.name).blocks(&[spec.name]).build();
        let part = Burning { kind: spec.kind };
        if let Err(error) = r.block_entity_part(&entity, part) {
            log::error!("{id}: {error:?}");
        }
        if spec.kind == Kind::WaterStrainer {
            strainer::register(r, &entity);
        }
        let mut own = ModFluidTanks::default();
        own.tanks = vec![TANK_MB as i32];
        own.inputs = vec![0];
        own.faces = std::array::from_fn(|_| vec![0]);
        own.filters = vec![vec![spec.fluid.into()]];
        r.block_fluids(&block, own);
        eu_machine::joins(r, &entity, eu_machine::nowhere, |_, _| {});
    }
}

struct Burning {
    kind: Kind,
}

#[mod_api::horizon_part]
impl BlockPart for Burning {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let side = Some(game::face(Side::Up));
        fluid_util::interact_with_fluid_handler(host, player, click.hand, level, click.pos, side)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Burning {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(burner) = Burner::of(self.kind, &options::get()) else {
            return;
        };
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let placed = !event.entity.nbt.contains_key(&ENERGY.into());
        let mut energy = match event.entity.nbt.get(&ENERGY.into()) {
            Some(Tag::Long(value)) => *value,
            _ => 0,
        };
        let mut own = machine::tank(&event.entity.nbt, 0, TANK_MB);
        let held = own.amount_mb();
        let (remains, left) = burner.burn(held, energy);
        if remains < held {
            own.drain(held - remains, true);
            machine::set_tanks(&mut event.entity.nbt, &[&own]);
        }
        let accepted = look::send(&mut game, pos, burner.ready(left));
        energy = left - i64::from(accepted) * 100;
        event.entity.nbt.insert(ENERGY.into(), Tag::Long(energy));
        look::active(&mut game, pos, own.amount_mb() > 0);
        if placed || game.game_time() % REFRESH_EVERY == 0 {
            look::connect(&mut game, pos, joined);
        }
    }
}

fn joined(game: &mut Game, pos: [i32; 3], side: Side) -> bool {
    let step = side.offset();
    let there = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
    let back = side.opposite();
    let fluid = game
        .level
        .capability(game.host, &FLUIDS, there, Some(game::face(back)))
        .is_some();
    fluid || eu::tile(game, there, back).is_some()
}
