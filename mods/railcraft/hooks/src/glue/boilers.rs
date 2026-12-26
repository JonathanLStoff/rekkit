//! The steam boiler: a firebox (solid or liquid fuel) on water tanks of low or high pressure, one multiblock.
//! The master alone holds the items, tanks and state; every other block forwards its fluids to it.

use super::owner;
use super::{machines, screens, structures};
use mod_api::*;
use rail::boiler::{Boiler, Shape};
use rail::factory::{Pile, Slot};
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::side::Direction;
use rekkit_hooks::game::Stack;
use rekkit_hooks::game::face;
use rekkit_hooks::{Entity, Game, machine};

pub const WATER: &str = "minecraft:water";
pub const STEAM: &str = "railcraft:steam";
const CREOSOTE: &str = "railcraft:creosote";
const BUILDCRAFT_FUEL: &str = "buildrust:fuel";
const FUEL_CAPACITY: u32 = 16_000;
pub const BUCKET: &str = "minecraft:bucket";
/// Liquid containers: (filled item, liquid, empty item). Every one holds 1000 mB.
const CONTAINERS: [(&str, &str, &str); 4] = [
    ("minecraft:water_bucket", WATER, BUCKET),
    ("railcraft:creosote_bucket", CREOSOTE, BUCKET),
    ("buildrust:bucket_fuel", BUILDCRAFT_FUEL, BUCKET),
    // `LiquidItems#getCreosoteOilBottle`: 1000 mB, emptied to a glass bottle (`LiquidManager#registerBottle`).
    (
        "railcraft:creosote_bottle",
        CREOSOTE,
        "minecraft:glass_bottle",
    ),
];
const BUCKET_MB: f32 = 1000.0;
const FIREBOX_LIQUID: &str = "railcraft:boiler_firebox_liquid";
const TANK_HIGH: &str = "railcraft:boiler_tank_pressure_high";
const BLOCKS: [&str; 4] = [
    "boiler_firebox_solid",
    "boiler_firebox_liquid",
    "boiler_tank_pressure_low",
    "boiler_tank_pressure_high",
];

/// The rules' view of a tank: its mB is an integer in the world but a fraction in the state. A pipe
/// that filled or drained the tank since the last tick shows as the difference from what was last
/// written, which is the rounded `held`.
pub fn reconcile(nbt: &Compound, index: usize, capacity: u32, held: f32) -> f32 {
    let amount = machine::tank(nbt, index, capacity).amount_mb() as f32;
    held + (amount - held.round())
}

/// Writes every tank of the master. `set_tanks` replaces the whole list, so all of them go in.
pub fn write_tanks(nbt: &mut Compound, tanks: &[(&str, f32, u32)]) {
    let made: Vec<FluidTank> = tanks
        .iter()
        .map(|&(fluid, amount, capacity)| {
            let mut tank = FluidTank::new(capacity);
            let mb = amount.round().clamp(0.0, capacity as f32) as u32;
            if mb > 0 {
                tank.contents = Some(FluidStack::new(fluid, mb));
            }
            tank
        })
        .collect();
    let refs: Vec<&FluidTank> = made.iter().collect();
    machine::set_tanks(nbt, &refs);
}

/// The screen's fluid id, as the sheets read it.
pub fn fluid_id(fluid: &str) -> i32 {
    match fluid {
        WATER => 1,
        STEAM => 2,
        CREOSOTE => 3,
        BUILDCRAFT_FUEL => 6,
        _ => 0,
    }
}

/// `FuelManager` boiler values, per 1000 mB: Creosote Oil (`LiquidItems`) and BuildRust's fuel
/// (`ModuleCore.addLiquidFuels`). Oil and lava are not boiler fuels.
fn fuel_value(fluid: &str) -> f32 {
    match fluid {
        CREOSOTE => 3200.0,
        BUILDCRAFT_FUEL => 96000.0,
        _ => 0.0,
    }
}

/// Takes one item with a burn time from the slots `range`, and returns its burn time. A bucket fuel leaves
/// its empty bucket in its slot (`InvTools.depleteItem`).
pub fn take_fuel(
    game: &mut Game,
    slots: &mut [Slot],
    range: std::ops::Range<usize>,
    most: &dyn Fn(&str) -> u32,
) -> Option<f32> {
    for index in range {
        let Some(pile) = slots[index].as_mut() else {
            continue;
        };
        let Some(key) = game.key(&pile.id) else {
            continue;
        };
        let value = game.host.item_burn_time(key).unwrap_or(0);
        if value <= 0 {
            continue;
        }
        let emptied = match pile.id.as_str() {
            "minecraft:lava_bucket" | "buildrust:bucket_fuel" => Some(BUCKET),
            _ => None,
        };
        pile.count -= 1;
        if pile.count == 0 {
            slots[index] = emptied.map(|empty| Pile {
                id: empty.into(),
                count: 1,
                most: most(empty),
                extra: None,
            });
        }
        return Some(value as f32);
    }
    None
}

/// The outer faces of the structure's own blocks (their ids start with `block`): the cell and the side it faces.
/// The link's box holds the pattern's border of air as well, so its edge is not the structure's.
pub fn faces_outside(
    game: &Game,
    link: &structures::Link,
    block: &str,
) -> Vec<([i32; 3], Direction)> {
    let [ox, oy, oz] = link.origin;
    let [sx, sy, sz] = link.size;
    let mut faces = Vec::new();
    for x in ox..ox + sx {
        for y in oy..oy + sy {
            for z in oz..oz + sz {
                if !game.native_block([x, y, z]).starts_with(block) {
                    continue;
                }
                for side in Direction::ALL {
                    let [dx, dy, dz] = side.offset();
                    if !game
                        .native_block([x + dx, y + dy, z + dz])
                        .starts_with(block)
                    {
                        faces.push(([x, y, z], side));
                    }
                }
            }
        }
    }
    faces
}

/// The explosion of a dry boiler, or of a steam or hot tank filled from cold.
pub fn burst(game: &mut Game, at: [i32; 3], strength: f32) {
    let level = game.level;
    let center = at.map(f64::from);
    let blast = level.explode(
        game.host,
        None,
        center,
        strength,
        false,
        ExplosionInteraction::Block,
        ExplosionSettings::default(),
    );
    if let Err(error) = blast {
        log::error!("no explosion at {at:?}: {error:?}");
    }
}

fn shape(game: &Game, link: &structures::Link) -> Shape {
    let [ox, oy, oz] = link.origin;
    let width = (link.size[0] - 2).max(1) as u32;
    let layers = (link.size[1] - 3).max(0) as u32;
    Shape {
        tanks: width * width * layers,
        high_pressure: game.native_block([ox + 1, oy + 2, oz + 1]) == TANK_HIGH,
    }
}

/// Whether slot `index` takes one more `id`.
fn can_add(slot: &Slot, id: &str) -> bool {
    match slot {
        None => true,
        Some(pile) => pile.id == id && pile.count < pile.most,
    }
}

/// Adds one `id` to slot `index`, or starts the slot with it.
fn add(slots: &mut [Slot], index: usize, id: &str, most: &dyn Fn(&str) -> u32) {
    if let Some(pile) = slots[index].as_mut() {
        pile.count += 1;
        return;
    }
    slots[index] = Some(Pile {
        id: id.into(),
        count: 1,
        most: most(id),
        extra: None,
    });
}

/// `TileBoilerFireboxSolid#process`: each tick one item of the stock (slots 3 to 5) goes into the burn slot (2).
fn stock_to_burn(slots: &mut [Slot]) {
    for index in 3..6 {
        let Some(pile) = slots[index].as_ref() else {
            continue;
        };
        let mut one = pile.clone();
        one.count = 1;
        match slots[2].as_mut() {
            None => slots[2] = Some(one),
            Some(burn)
                if burn.id == one.id && burn.extra == one.extra && burn.count < burn.most =>
            {
                burn.count += 1;
            }
            Some(_) => continue,
        }
        take(slots, index);
        return;
    }
}

/// Takes one item out of slot `index`.
fn take(slots: &mut [Slot], index: usize) {
    if let Some(pile) = slots[index].as_mut() {
        pile.count -= 1;
        if pile.count == 0 {
            slots[index] = None;
        }
    }
}

/// `LiquidManager#processContainers` for one tank, every 8 ticks: a filled container empties into the tank
/// when the tank takes its liquid and the output takes the empty one; otherwise an empty container fills
/// from the tank. `fluid` and `mb` are the tank; nothing moves into a full or different output.
pub fn process_containers(
    slots: &mut [Slot],
    (input, output): (usize, usize),
    (fluid, mb): (&mut String, &mut f32),
    cap: f32,
    takes: fn(&str) -> bool,
    most: &dyn Fn(&str) -> u32,
) {
    let Some(id) = slots[input].as_ref().map(|pile| pile.id.clone()) else {
        return;
    };
    if let Some(&(_, liquid, empty)) = CONTAINERS.iter().find(|c| c.0 == id) {
        if takes(liquid)
            && (fluid.is_empty() || fluid.as_str() == liquid)
            && *mb + BUCKET_MB <= cap
            && can_add(&slots[output], empty)
        {
            *fluid = liquid.to_string();
            *mb += BUCKET_MB;
            add(slots, output, empty, most);
            take(slots, input);
        }
    } else if let Some(&(filled, _, _)) = CONTAINERS
        .iter()
        .find(|c| c.2 == id && c.1 == fluid.as_str())
        && *mb >= BUCKET_MB
        && can_add(&slots[output], filled)
    {
        *mb -= BUCKET_MB;
        if *mb <= 0.0 {
            fluid.clear();
        }
        add(slots, output, filled, most);
        take(slots, input);
    }
}

fn tick_boiler(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(link) = structures::own(&entity.nbt).filter(|link| link.master == pos) else {
        return;
    };
    let shape = shape(game, &link);
    let [ox, oy, oz] = link.origin;
    let firebox = [ox + 1, oy + 1, oz + 1];
    let liquid = game.native_block(firebox) == FIREBOX_LIQUID;
    let water_cap = shape.water_capacity();
    let steam_cap = shape.steam_capacity();
    let clock = game.game_time();
    let bucket_most = machines::stack_size(game, BUCKET);

    let mut state = machine::load::<Boiler>(&entity.nbt).unwrap_or_default();
    let water_before = state.water;
    state.water = reconcile(&entity.nbt, 0, water_cap as u32, state.water);
    state.steam = reconcile(&entity.nbt, 1, steam_cap as u32, state.steam);
    let mut slots = machines::piles(game, &entity.items);
    let before = slots.clone();
    let fuel = machine::tank(&entity.nbt, 2, FUEL_CAPACITY);
    let mut water_fluid = WATER.to_string();
    let mut fuel_fluid = fuel.fluid_id().unwrap_or("").to_string();
    let mut fuel_mb = fuel.amount_mb() as f32;
    // `TileBoilerFirebox#processBuckets` runs every 8 ticks: water on tank 0, then the liquid fuel on tank 2.
    if clock % 8 == 0 {
        process_containers(
            &mut slots,
            (0, 1),
            (&mut water_fluid, &mut state.water),
            water_cap,
            |fluid| fluid == WATER,
            &|id| machines::stack_size(game, id),
        );
        if liquid {
            process_containers(
                &mut slots,
                (0, 1),
                (&mut fuel_fluid, &mut fuel_mb),
                FUEL_CAPACITY as f32,
                |fluid| fuel_value(fluid) > 0.0,
                &|id| machines::stack_size(game, id),
            );
        }
    }
    if !liquid {
        stock_to_burn(&mut slots);
    }
    // Water that arrived in an empty boiler at 300 heat or more blows it up (`TileBoiler#explode`),
    // from a pipe or a bucket. The fill is already in the tank, so it is taken out again here.
    let explode = water_before <= 0.0 && state.water >= 1.0 && state.heat >= 300.0;
    if explode {
        state.water = 0.0;
    }

    let tick = {
        let mut fuel = || -> Option<f32> {
            if liquid {
                let value = fuel_value(&fuel_fluid);
                if fuel_mb <= 0.0 || value <= 0.0 {
                    return None;
                }
                let taken = fuel_mb.min(1000.0);
                fuel_mb -= taken;
                if fuel_mb <= 0.0 {
                    fuel_fluid.clear();
                }
                Some(value * taken / 1000.0)
            } else {
                take_fuel(game, &mut slots, 2..3, &|_| bucket_most)
            }
        };
        state.tick(shape, &mut fuel)
    };

    // Steam goes out of every tank block to the steam users that touch it (`TileBoiler#findOutputs`).
    let mut steam_out = state.outflow(shape);
    if steam_out > 0.0 {
        for (at, side) in faces_outside(game, &link, "railcraft:boiler_") {
            if steam_out < 1.0 {
                break;
            }
            let [dx, dy, dz] = side.offset();
            let neighbour = [at[0] + dx, at[1] + dy, at[2] + dz];
            let user = game.native_block(neighbour);
            // An engine without a redstone signal takes no steam; the turbine always does.
            let off = user.starts_with("railcraft:engine_")
                && game.native_neighbor_signal(neighbour) == 0;
            if off || !STEAM_USERS.contains(&user.as_str()) {
                continue;
            }
            let sent = game.fill_fluid(
                neighbour,
                Some(face(side.opposite())),
                STEAM,
                steam_out.floor() as u32,
                true,
            );
            steam_out -= sent as f32;
        }
    }
    state.steam += steam_out;

    machines::write_back(game, &before, &slots, &mut entity.items);
    let burning = tick.burning;
    game.native_set_block_property(firebox, "lit", if burning { "true" } else { "false" });

    let mut tanks = vec![
        (WATER, state.water, water_cap as u32),
        (STEAM, state.steam, steam_cap as u32),
    ];
    if liquid {
        tanks.push((fuel_fluid.as_str(), fuel_mb, FUEL_CAPACITY));
    }
    write_tanks(&mut entity.nbt, &tanks);
    machine::store(&mut entity.nbt, &state);

    let heat = (state.heat / shape.max_heat() * 43.0).clamp(0.0, 43.0) as i32;
    let mut data = vec![
        fluid_id(WATER),
        machines::height(state.water, water_cap as u32, 47.0),
        fluid_id(STEAM),
        machines::height(state.steam, steam_cap as u32, 47.0),
    ];
    if liquid {
        data.push(fluid_id(&fuel_fluid));
        data.push(machines::height(fuel_mb, FUEL_CAPACITY, 47.0));
    }
    data.push(heat);
    data.push(if burning { 12 } else { 0 });
    entity.data = data;

    if explode {
        burst(game, pos, shape.blast());
    }
}

/// `TileBoilerFireboxSolid#g`: each tick one fuel item from a chest beside the firebox goes into the
/// master's stock (slots 3 to 5), when the stock takes it. The master is not found by position in its own tick, so
/// its slots are then `entity`'s.
fn pull_fuel(game: &mut Game, pos: [i32; 3], entity: &mut Entity, master: [i32; 3]) {
    let stocked: [Option<Stack>; 3] = std::array::from_fn(|index| {
        let slot = if master == pos {
            entity.items.get(index + 3).cloned().flatten()
        } else {
            game.item_slot(master, index as u32 + 3)
        };
        slot.map(|there| game.stack(&there))
    });
    for side in [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ] {
        let [dx, dy, dz] = side.offset();
        let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        if game.native_block(at).starts_with("railcraft:boiler_") {
            continue;
        }
        for (index, slot) in game.stored(at).into_iter().enumerate() {
            let Some(item) = slot else {
                continue;
            };
            let held = game.stack(&item);
            let burns = game
                .key(&held.item)
                .is_some_and(|key| game.host.item_burn_time(key).unwrap_or(0) > 0);
            if !burns {
                continue;
            }
            let most = machines::stack_size(game, &held.item);
            let stock = stocked.iter().position(|there| {
                there
                    .as_ref()
                    .is_none_or(|there| there.item == held.item && there.count < most)
            });
            let Some(stock) = stock else {
                return;
            };
            if game.native_extract_item(at, face(side.opposite()), index, 1) == 1 {
                let count = stocked[stock].as_ref().map_or(0, |there| there.count);
                let made = game.engine(&Stack {
                    item: held.item.clone(),
                    count: count + 1,
                    damage: 0,
                    extra: None,
                });
                if let Some(made) = made {
                    if master == pos {
                        entity.items[stock + 3] = Some(made);
                    } else {
                        game.set_item_slot(master, stock as u32 + 3, Some(made));
                    }
                }
            }
            return;
        }
    }
}
fn fluids(liquid: bool) -> ModFluidTanks {
    let mut own = ModFluidTanks::default();
    // The largest boiler (9 tanks of 4 layers, high pressure): a block config has one capacity, so
    // a smaller boiler takes more than its own tanks hold until the capacity follows its size.
    own.tanks = if liquid {
        vec![144_000, 1_152_000, FUEL_CAPACITY as i32]
    } else {
        vec![144_000, 1_152_000]
    };
    own.inputs = if liquid { vec![0, 2] } else { vec![0] };
    own.outputs = vec![1];
    own.filters = if liquid {
        vec![
            vec![WATER.into()],
            vec![STEAM.into()],
            vec!["#railcraft:boiler_fuel".into()],
        ]
    } else {
        vec![vec![WATER.into()], vec![STEAM.into()]]
    };
    let count = own.tanks.len();
    own.faces = std::array::from_fn(|_| (0..count).collect());
    own
}

fn all_slots(_: Option<mod_api::Direction>) -> &'static [usize] {
    &[0, 1, 2, 3, 4, 5]
}

/// The steam users a boiler gives steam to: its engines and turbine (`TileBoiler#findOutputs`).
pub const STEAM_USERS: [&str; 4] = [
    "railcraft:engine_steam_hobby",
    "railcraft:engine_steam_low",
    "railcraft:engine_steam_high",
    "railcraft:turbine",
];

/// A structure's fluid handler, limited: each tank takes at most `limits[index]` in all (0 refuses), only
/// the `allowed` tanks, and gives out only when `drain` is set. Reached through a non-master block of the
/// structure; the master's own faces keep the block's configured capacity.
pub(super) struct Room<R: 'static> {
    pub own: Capability<dyn ResourceHandler<R>>,
    pub allowed: &'static [usize],
    pub limits: Vec<u32>,
    pub drain: bool,
}

impl<R: 'static> Room<R> {
    fn limit(&self, index: usize) -> u32 {
        self.limits.get(index).copied().unwrap_or(0)
    }
}

impl<R: 'static> ResourceHandler<R> for Room<R> {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<R> {
        if self.allowed.contains(&index) {
            self.own.resource(host, index)
        } else {
            None
        }
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if self.allowed.contains(&index) {
            self.own.amount(host, index)
        } else {
            0
        }
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &R) -> u32 {
        if self.allowed.contains(&index) {
            self.own
                .capacity(host, index, resource)
                .min(self.limit(index))
        } else {
            0
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &R,
        amount: u32,
    ) -> u32 {
        if !self.allowed.contains(&index) {
            return 0;
        }
        let room = self
            .limit(index)
            .saturating_sub(self.own.amount(host, index));
        let amount = amount.min(room);
        if amount == 0 {
            return 0;
        }
        self.own.insert(host, tx, index, resource, amount)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &R,
        amount: u32,
    ) -> u32 {
        if !self.allowed.contains(&index) || !self.drain {
            return 0;
        }
        self.own.extract(host, tx, index, resource, amount)
    }
}

pub struct BoilerBlock(pub &'static str);

#[mod_api::horizon_part]
impl BlockPart for BoilerBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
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
}

#[mod_api::horizon_part]
impl BlockEntityPart for BoilerBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let solid = self.0.ends_with("firebox_solid");
        machines::ticked(host, event, move |game, pos, entity| {
            if solid && let Some(link) = structures::own(&entity.nbt) {
                pull_fuel(game, pos, entity, link.master);
            }
            tick_boiler(game, pos, entity);
        });
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        // Only the firebox opens: a click on a tank opens the master's screen through the structure.
        if !self.0.contains("firebox") {
            return None;
        }
        screens::sheet(self.0).map(screens::screen)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if let Some(sheet) = screens::sheet(self.0) {
            screens::draw(sheet, event);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in BLOCKS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, BoilerBlock(name)) {
            log::error!("railcraft:{name}: {error:?}");
        }
        let block = r.block_key(&super::id(name));
        if name.contains("firebox") {
            r.block_fluids(&block, fluids(name == "boiler_firebox_liquid"));
            if let Some(sheet) = screens::sheet(name) {
                screens::container(
                    r,
                    name,
                    sheet,
                    [&[0, 1], &[0, 1, 2, 3, 4, 5], &[0, 1, 2, 3, 4, 5]],
                );
            }
        }
        r.block_entity_capability_before_game(&FLUIDS, &entity, |host, at| {
            let mut game = Game::at(&mut *host, at.level);
            let held = structures::master(&mut game, at.pos)?;
            if held.master == at.pos {
                return None;
            }
            let shape = shape(&game, &held);
            let limits = vec![
                shape.water_capacity() as u32,
                shape.steam_capacity() as u32,
                FUEL_CAPACITY,
            ];
            let own = at.level.capability(host, &FLUIDS, held.master, at.side)?;
            Some(Box::new(Room {
                own,
                allowed: &[0, 1, 2],
                limits,
                drain: false,
            }))
        });
        structures::offer_items(r, &entity, all_slots);
    }
}
