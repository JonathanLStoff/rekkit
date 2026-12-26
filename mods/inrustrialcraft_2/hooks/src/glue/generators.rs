//! The generators (`TileEntityBaseGenerator`): fuel, lava, water, sun and wind.

use super::{eu, kit, label, net};
use ic2::Direction;
use ic2::generator::{
    Around, CHARGE_SLOT, FUEL_SLOT, Fuel, Generator, Kind, MAX_LAVA, MAX_WATER, Wind, Work,
    sun_visible,
};
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game, machine};
use std::sync::Mutex;

const KINDS: [(&str, Kind); 5] = [
    ("generator", Kind::Generator),
    ("geothermal_generator", Kind::Geothermal),
    ("water_mill", Kind::WaterMill),
    ("solar_panel", Kind::SolarPanel),
    ("wind_mill", Kind::WindMill),
];
const CHARGE: usize = CHARGE_SLOT as usize;
const FUEL: usize = FUEL_SLOT as usize;
/// What the last item in the generator burned for (`itemFuelTime`); the gauge goes by it.
const LAST: &str = "last_fuel";
const WIND_EVERY: i64 = 128;

/// `IC2.windStrength`, with the time it last changed.
static WIND: Mutex<Option<(Wind, i64)>> = Mutex::new(None);

pub fn stopped() {
    if let Ok(mut wind) = WIND.lock() {
        *wind = None;
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in KINDS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, GeneratorBlock(kind)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        eu::joins(r, &entity, eu::nowhere);
        let below: &[usize] = if kind.burns() { &[FUEL] } else { &[CHARGE] };
        kit::container(
            r,
            name,
            kind.slots() as usize,
            [below, &[CHARGE], &[CHARGE]],
        );
    }
}

struct GeneratorBlock(Kind);

#[mod_api::horizon_part]
impl BlockPart for GeneratorBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for GeneratorBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, |game, pos, entity| {
            tick(game, pos, entity, self.0)
        });
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = self.0 != Kind::SolarPanel;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let name = match self.0 {
            Kind::Generator => "generators.generator_loop",
            Kind::Geothermal => "generators.geothermal_loop",
            Kind::WaterMill => "generators.watermill_loop",
            Kind::WindMill => "generators.wind_gen_loop",
            Kind::SolarPanel => return,
        };
        let state = host.block_state_string(event.state);
        let active = state.is_some_and(|state| state.contains("active=true"));
        kit::hum(host, event.pos, active, name);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(match self.0 {
            Kind::Generator | Kind::Geothermal => kit::screen(&[[65.0, 17.0], [65.0, 53.0]]),
            Kind::WaterMill => kit::screen(&[[80.0, 17.0], [80.0, 53.0]]),
            Kind::SolarPanel | Kind::WindMill => kit::screen(&[[80.0, 26.0]]),
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let (first, second) = (at(0), at(1));
        let (texture, title) = match self.0 {
            Kind::Generator => ("inrustrialcraft_2:gui/gui_generator", "Generator"),
            Kind::Geothermal => (
                "inrustrialcraft_2:gui/gui_geo_generator",
                "Geothermal Generator",
            ),
            Kind::WaterMill => ("inrustrialcraft_2:gui/gui_water_generator", "Water Mill"),
            Kind::SolarPanel => ("inrustrialcraft_2:gui/gui_solar_generator", "Solar Panel"),
            Kind::WindMill => ("inrustrialcraft_2:gui/gui_wind_generator", "Wind Mill"),
        };
        let mut page = Page::new(event.draw, event.origin, texture, kit::SIZE);
        match self.0 {
            Kind::Generator => {
                // One more than the height, so that a flame about to go out still counts.
                if first > 0 {
                    let flame = first as f32 - 1.0;
                    page.part(
                        [66.0, 48.0 - flame],
                        [176.0, 12.0 - flame],
                        [14.0, flame + 2.0],
                    );
                }
                page.part([94.0, 35.0], [176.0, 14.0], [second as f32, 17.0]);
            }
            Kind::Geothermal => {
                kit::bolt(&mut page, [66.0, 36.0], first);
                page.part([89.0, 39.0], [177.0, 19.0], [second as f32, 6.0]);
            }
            Kind::WaterMill => kit::bolt(&mut page, [80.0, 36.0], first),
            Kind::SolarPanel => {
                if first > 0 {
                    page.part([80.0, 45.0], [176.0, 0.0], [14.0, 14.0]);
                }
            }
            Kind::WindMill => {
                kit::bolt(&mut page, [80.0, 45.0], first);
                let hot = second as f32;
                page.part([80.0, 59.0 - hot], [176.0, 28.0 - hot], [14.0, hot]);
            }
        }
        kit::labels(&mut page, title);
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let mut state = machine::load::<Generator>(&entity.nbt).unwrap_or_default();
    let around = if state.looks(kind) {
        look(game, pos, kind)
    } else {
        Around::default()
    };
    let mut last = machine::get::<i32>(&entity.nbt, LAST).unwrap_or(0);
    let mut slots = Slots {
        game,
        entity,
        kind,
        last: &mut last,
    };
    let done = state.tick(kind, &around, &mut slots);
    if done.broke {
        break_down(game, pos, done.sticks);
        return;
    }
    if done.active_changed {
        kit::set_active(game, pos, state.active);
    }
    if done.offer > 0 {
        let left = net::emit(game, pos, &Direction::ALL, done.offer);
        state.sent(done.offer - left);
    }
    machine::put(&mut entity.nbt, LAST, &last);
    machine::store(&mut entity.nbt, &state);
    entity.data = match kind {
        Kind::Generator => vec![
            if state.fuel > 0 {
                kit::scaled(state.fuel, last, 12) + 1
            } else {
                0
            },
            kit::scaled(state.energy, kind.capacity(), 24),
        ],
        Kind::Geothermal => vec![
            kit::scaled(state.fuel, MAX_LAVA, 14),
            kit::scaled(state.energy, kind.capacity(), 22),
        ],
        Kind::WaterMill => vec![kit::scaled(state.fuel, MAX_WATER, 14)],
        Kind::SolarPanel => vec![i32::from(state.sun())],
        Kind::WindMill => {
            let wind = state.wind_power();
            let part = |power: f64| (power * 14.0).clamp(0.0, 14.0) as i32;
            vec![part(wind / 3.0), part((wind - 5.0) / 5.0)]
        }
    };
}

/// Too much wind: a plain generator is left of the mill, with some sticks.
fn break_down(game: &mut Game, pos: [i32; 3], sticks: u32) {
    let facing = label(kit::facing(game, pos));
    game.set_block(pos, "inrustrialcraft_2:generator");
    game.native_set_block_property(pos, "facing", facing);
    if sticks > 0 {
        game.pop_resource(pos, kit::made("minecraft:stick", sticks));
    }
}

fn look(game: &mut Game, pos: [i32; 3], kind: Kind) -> Around {
    let (rain, thunder) = game.native_weather();
    let mut around = Around {
        height: pos[1],
        raining: rain > 0.2,
        thundering: thunder > 0.9,
        ..Around::default()
    };
    match kind {
        Kind::WaterMill => {
            around.water_blocks = count(game, pos, [1, 1, 1, 1], |id| id == "minecraft:water")
        }
        Kind::SolarPanel => {
            let above = [pos[0], pos[1] + 1, pos[2]];
            let overworld = game.level.dimension() == DimensionKey::OVERWORLD;
            let sees = game.level.can_see_sky(game.host, above).unwrap_or(false);
            let day = (0..12_542).contains(&game.native_day_time().rem_euclid(24_000));
            // Rain does not reach the ground in a desert (`BiomeGenDesert`).
            let dry = game.level.biome_at(game.host, above);
            let dry = dry.is_some_and(|biome| biome == "minecraft:desert");
            around.sun_visible = sun_visible(
                day,
                !overworld,
                sees,
                dry,
                around.raining,
                around.thundering,
            );
        }
        Kind::WindMill => {
            let air = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
            around.obscured = count(game, pos, [4, 2, 4, 4], |id| !air.contains(&id)) - 1;
            around.wind_strength = wind(game);
        }
        Kind::Generator | Kind::Geothermal => {}
    }
    around
}

/// The blocks around that fit, in a box so far out to the west and east, down, up, and to the
/// north and south.
fn count(
    game: &Game,
    pos: [i32; 3],
    [x, down, up, z]: [i32; 4],
    fits: impl Fn(&str) -> bool,
) -> i32 {
    let mut found = 0;
    for dx in -x..=x {
        for dy in -down..=up {
            for dz in -z..=z {
                let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                found += i32::from(fits(&game.native_block(at)));
            }
        }
    }
    found
}

/// `IC2#updateWind`: the wind of the overworld, brought up to the time.
fn wind(game: &mut Game) -> i32 {
    let step = game.game_time() / WIND_EVERY;
    let mut below = |n: u32| kit::roll(game, n);
    let Ok(mut wind) = WIND.lock() else { return 0 };
    let (wind, last) = wind.get_or_insert_with(|| (Wind::new(below(10)), step));
    // A long time without a mill to ask is as good as a short one.
    for _ in 0..(step - *last).clamp(0, 100) {
        wind.update(true, &mut below);
    }
    *last = step;
    wind.strength
}

struct Slots<'a, 'b> {
    game: &'a mut Game<'b>,
    entity: &'a mut Entity,
    kind: Kind,
    last: &'a mut i32,
}

impl Work for Slots<'_, '_> {
    fn burn(&mut self) -> Fuel {
        let Some(Some(item)) = self.entity.items.get(FUEL) else {
            return Fuel::default();
        };
        let id = self.game.item_id(item.item());
        let fuel = match (self.kind, id.as_str()) {
            (Kind::Generator, "minecraft:lava_bucket") => return Fuel::default(),
            (Kind::Generator, _) => Fuel {
                amount: kit::burn_time(self.game, item) / 4,
                rate: None,
            },
            (Kind::Geothermal, "minecraft:lava_bucket" | "inrustrialcraft_2:lava_cell") => Fuel {
                amount: 1000,
                rate: None,
            },
            (Kind::WaterMill, "minecraft:water_bucket") => Fuel {
                amount: 500,
                rate: Some(1),
            },
            (Kind::WaterMill, "inrustrialcraft_2:water_cell") => Fuel {
                amount: 500,
                rate: Some(2),
            },
            _ => return Fuel::default(),
        };
        if fuel.amount <= 0 {
            return Fuel::default();
        }
        if self.kind == Kind::Generator {
            *self.last = fuel.amount;
        }
        let left = self.game.host.item_crafting_remainder(item);
        let left = left.or_else(|| kit::less(self.game, item, 1));
        self.entity.items[FUEL] = left;
        fuel
    }

    fn charge(&mut self, available: i32, tier: i32) -> i32 {
        let Some(slot) = self.entity.items.get_mut(CHARGE) else {
            return 0;
        };
        kit::charge(self.game, slot, available, tier)
    }

    fn below(&mut self, n: u32) -> u32 {
        kit::roll(self.game, n)
    }
}
