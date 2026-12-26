//! The water tank and the iron tank. Both keep their liquid in the master's own tank; the water tank
//! takes rain, the iron tank's walls, gauges and valves all forward their pipes to the master.

use super::owner;
use super::structures::{self, Link};
use super::{machines, screens};
use mod_api::*;
use rail::factory::{Pile, Slot, rain_water};
use rekkit_core::side::Direction as Side;
use rekkit_hooks::game::face;
use rekkit_hooks::{Entity, Game, machine};
use serde::{Deserialize, Serialize};

const WATER: &str = "minecraft:water";
const BUCKET: f32 = 1_000.0;
/// The water tank's tank, in mB.
const WATER_CAPACITY: u32 = 400_000;
/// Per iron tank block of the structure, mB. The tank's real capacity is by its size.
const IRON_BLOCK_MB: u32 = 16_000;
/// The most the water tank pushes out to its neighbours in a tick, in mB.
const PUSH: f32 = 40.0;
const LAVA: &str = "minecraft:lava";
/// The buckets the iron tank exchanges with its liquids.
const IRON_BUCKETS: &[(&str, &str)] = &[
    ("minecraft:water_bucket", WATER),
    ("minecraft:lava_bucket", LAVA),
];
const WATER_BUCKETS: &[(&str, &str)] = &[("minecraft:water_bucket", WATER)];

/// The water tank's state: the fraction of a mB the rain brings that the tank cannot hold yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct WaterState {
    fraction: f32,
}

/// The rain a water tank takes in a rate of 8 ticks; none in the Nether (`TileTankWater#g`). The
/// humidity is the biome's downfall at the master, and 0.5 where the biome is unknown.
/// shortcut: snowy is never seen (no biome snow check in the hooks API), so snow counts as rain;
/// upgrade when a biome's precipitation kind can be read.
fn rain(game: &Game, link: &Link) -> f32 {
    if game.level.dimension_id() == "minecraft:the_nether" {
        return 0.0;
    }
    let [x, y, z] = link.origin;
    let [w, h, d] = link.size;
    let sees_sky =
        (x..x + w).any(|cx| (z..z + d).any(|cz| game.native_light([cx, y + h, cz]).1 == 15));
    let (rain, _) = game.native_weather();
    let biome = game
        .level
        .biome_at(&*game.host, [x, y, z])
        .and_then(|id| game.level.biome_properties(&*game.host, &id));
    let humidity = biome.map_or(0.5, |b| b.downfall);
    rain_water(humidity, sees_sky, rain > 0.2, false)
}

/// Whether one more of `id` fits in `slot`.
fn room(slot: &Slot, id: &str) -> bool {
    match slot {
        None => true,
        Some(pile) => pile.id == id && pile.count < pile.most,
    }
}

fn one(game: &Game, id: &str) -> Pile {
    Pile {
        id: id.to_string(),
        count: 1,
        most: machines::stack_size(game, id),
        extra: None,
    }
}

/// Moves one bucket between slot 0 and the tank, as `LiquidManager#processContainers` does every 8
/// ticks: a full bucket of a liquid the tank takes empties into it, and an empty bucket takes the
/// tank's liquid. The empty bucket goes to slot 1; nothing moves when slot 1 has no room.
fn buckets(
    game: &Game,
    slots: &mut [Slot],
    tank: &mut (Option<String>, f32),
    capacity: u32,
    items: &[(&str, &str)],
) {
    let Some(input) = slots[0].as_ref().map(|pile| pile.id.clone()) else {
        return;
    };
    let (fluid, mb) = tank;
    if let Some((_, liquid)) = items.iter().find(|(full, _)| *full == input) {
        let takes = fluid.as_deref().is_none_or(|held| held == *liquid);
        if takes && *mb + BUCKET <= capacity as f32 && room(&slots[1], "minecraft:bucket") {
            *fluid = Some(liquid.to_string());
            *mb += BUCKET;
            take_one(&mut slots[0]);
            give_one(game, &mut slots[1], "minecraft:bucket");
        }
    } else if input == "minecraft:bucket" {
        let Some((full, _)) = items
            .iter()
            .find(|(_, liquid)| fluid.as_deref() == Some(*liquid))
        else {
            return;
        };
        if *mb >= BUCKET && room(&slots[1], full) {
            *mb -= BUCKET;
            if *mb < 1.0 {
                *fluid = None;
            }
            take_one(&mut slots[0]);
            give_one(game, &mut slots[1], full);
        }
    }
}

/// Takes one item off a slot.
fn take_one(slot: &mut Slot) {
    match slot {
        Some(pile) if pile.count > 1 => pile.count -= 1,
        _ => *slot = None,
    }
}

/// Adds one `id` to a slot that `room` has said takes it.
fn give_one(game: &Game, slot: &mut Slot, id: &str) {
    match slot {
        Some(pile) => pile.count += 1,
        None => *slot = Some(one(game, id)),
    }
}

/// Pushes water to the neighbours of the structure, not to its own blocks, up to 40 mB.
fn push(game: &mut Game, link: &Link, mb: &mut f32) {
    let mut left = mb.min(PUSH).floor() as u32;
    let start = left;
    'cells: for at in structures::blocks(game, link) {
        for side in [Side::Down, Side::North, Side::South, Side::East, Side::West] {
            if left == 0 {
                break 'cells;
            }
            let [x, y, z] = at;
            let [dx, dy, dz] = side.offset();
            let next = [x + dx, y + dy, z + dz];
            if structures::link(game, next).is_some_and(|other| other.origin == link.origin) {
                continue;
            }
            let took = game.fill_fluid(next, face(side.opposite()), WATER, left, true);
            left -= took.min(left);
        }
    }
    *mb -= (start - left) as f32;
}

/// The water tank's tick, on the master only.
fn tick_water(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(link) = structures::own(&entity.nbt).filter(|link| link.master == pos) else {
        return;
    };
    let clock = game.game_time();
    let mut state = machine::load::<WaterState>(&entity.nbt).unwrap_or_default();
    let mut mb = machines::tank_mb(&entity.nbt, WATER_CAPACITY) + state.fraction;
    if clock % 8 == 0 {
        mb += rain(game, &link);
        let mut all = machines::piles(game, &entity.items);
        let before = all.clone();
        let mut tank = (Some(WATER.to_string()), mb);
        buckets(game, &mut all, &mut tank, WATER_CAPACITY, WATER_BUCKETS);
        mb = tank.1;
        machines::write_back(game, &before, &all, &mut entity.items);
    }
    push(game, &link, &mut mb);
    let whole = mb.floor();
    state.fraction = mb - whole;
    machines::set_tank_mb(&mut entity.nbt, WATER, whole, WATER_CAPACITY);
    entity.data = vec![
        if whole >= 1.0 { 1 } else { 0 },
        machines::height(whole, WATER_CAPACITY, 47.0),
    ];
    machine::store(&mut entity.nbt, &state);
}

/// The fluid id and mB of the iron tank's tank, whatever liquid it holds.
fn iron_tank(nbt: &Compound) -> (Option<String>, f32) {
    let tank = machine::tank(nbt, 0, i32::MAX as u32);
    (tank.fluid_id().map(str::to_string), tank.amount_mb() as f32)
}

/// The screen's fluid number for a liquid (`screens::fluid`'s table).
fn fluid_number(fluid: Option<&str>) -> i32 {
    match fluid {
        Some("minecraft:water") => 1,
        Some("minecraft:lava") => 4,
        Some("buildrust:oil") => 5,
        Some("buildrust:fuel") => 6,
        _ => 0,
    }
}

/// The iron tank's tick, on the master only. Any liquid stays as it is; a tank over its size loses
/// the excess, as the original refuses it.
/// shortcut: the engine takes up to i32::MAX mB per tank, so the cut happens here, once a tick.
fn tick_iron(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(link) = structures::own(&entity.nbt).filter(|link| link.master == pos) else {
        return;
    };
    let [w, h, d] = link.size;
    let capacity = (w * h * d) as u32 * IRON_BLOCK_MB;
    let (fluid, amount) = iron_tank(&entity.nbt);
    // `TankManager#setCapacity`: a tank over its size is cut to it.
    let mut tank = (fluid, amount.min(capacity as f32));
    if game.game_time() % 8 == 0 {
        let mut all = machines::piles(game, &entity.items);
        let before = all.clone();
        buckets(game, &mut all, &mut tank, capacity, IRON_BUCKETS);
        machines::write_back(game, &before, &all, &mut entity.items);
    }
    let liquid = tank.0.clone().unwrap_or_else(|| WATER.to_string());
    machines::set_tank_mb(&mut entity.nbt, &liquid, tank.1, capacity);
    entity.data = vec![
        fluid_number(tank.0.as_deref()),
        machines::height(tank.1, capacity, 47.0),
    ];
}

/// A block of the water tank.
#[derive(Clone, Copy)]
struct TankBlock {
    water: bool,
}

#[mod_api::horizon_part]
impl BlockPart for TankBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        structures::click(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        structures::open_empty(host, event)
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
        Flow::Continue
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TankBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if self.water {
            machines::ticked(host, event, tick_water);
        } else {
            machines::ticked(host, event, tick_iron);
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(screens::sheet("tank_water")?))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if let Some(sheet) = screens::sheet("tank_water") {
            screens::draw(sheet, event);
        }
    }
}

/// Water tank: the input is from above (the tank's top takes water), and nothing comes out
/// except through the tank's own push.
fn water_sides(side: Option<Direction>) -> &'static [usize] {
    match side {
        Some(Direction::Up) | None => &[0],
        Some(_) => &[],
    }
}

/// The tank's own fluid, the pipes' way in and out of it, for every block of the kind.
fn tank_fluids(capacity: i32, faces: [Vec<usize>; 6], filter: Option<&str>) -> ModFluidTanks {
    let mut own = ModFluidTanks::default();
    own.tanks = vec![capacity];
    own.inputs = vec![0];
    own.outputs = if filter.is_some() { vec![] } else { vec![0] };
    own.faces = faces.map(|face| face.into_iter().collect());
    if let Some(fluid) = filter {
        own.filters = vec![vec![fluid.to_string()]];
    }
    own
}

pub fn register(r: &mut dyn Registrar) {
    let water = r
        .block_entity_type("tank_water")
        .blocks(&["tank_water"])
        .build();
    if let Err(error) = r.block_entity_part(&water, TankBlock { water: true }) {
        log::error!("railcraft:tank_water: {error:?}");
    }
    let block = r.block_key(&super::id("tank_water"));
    let faces = [vec![], vec![0], vec![], vec![], vec![], vec![]];
    r.block_fluids(
        &block,
        tank_fluids(WATER_CAPACITY as i32, faces, Some(WATER)),
    );
    structures::offer_inflow(r, &water, water_sides);
    screens::container(
        r,
        "tank_water",
        screens::sheet("tank_water").expect("a water tank screen"),
        [&[], &[], &[]],
    );

    for name in ["tank_iron_wall", "tank_iron_gauge", "tank_iron_valve"] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, TankBlock { water: false }) {
            log::error!("railcraft:{name}: {error:?}");
        }
        // The master's own storage: any of the three can be the master. The engine's cap is above
        // any size, so `tick_iron` cuts to the structure's capacity.
        let block = r.block_key(&super::id(name));
        let faces = std::array::from_fn(|_| vec![0]);
        r.block_fluids(&block, tank_fluids(i32::MAX, faces, None));
        if name == "tank_iron_valve" {
            structures::offer_valves(r, &entity);
        } else {
            structures::offer_nothing(r, &entity);
        }
        screens::container(
            r,
            name,
            screens::sheet("tank_iron").expect("an iron tank screen"),
            [&[], &[], &[]],
        );
    }
}
