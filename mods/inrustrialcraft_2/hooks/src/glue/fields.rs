//! The field machines in the world: the adapter that lets `ic2::field` ask the game, and the
//! magnetizer, tesla coil and terraformer (`TileEntityMagnetizer`, `TileEntityTesla`,
//! `TileEntityTerra`). The rules are in `ic2::field`.

use super::{eu, explosives, kit};
use ic2::Stack as Item;
use ic2::energy::Buffer;
use ic2::field::teleporter::{Magnetizer, Teleporter, Tesla, weight_of};
use ic2::field::terraformer::Terraformer;
use ic2::field::{self, Body, BodyKind, Fluid, Liquid, World};
use ic2::generator::{Generator, MAX_LAVA};
use mod_api::*;
use rekkit_hooks::{Entity, Game, bridge, machine};
use std::cell::RefCell;

/// The block id a machine reads as when its chunk is not loaded: not free space, never mined.
pub const UNLOADED: &str = "minecraft:void_air";
/// The block state the magnetizer and fences use (a block property named `state`).
const STATE: &str = "state";
const TESLA_DAMAGE: &str = "inrustrialcraft_2:electricity";
const TELEPORTER: &str = "inrustrialcraft_2:teleporter";
const PUMP: &str = "inrustrialcraft_2:pump";
const OAK_SAPLING: &str = "minecraft:oak_sapling";
const GEOTHERMAL: &str = "inrustrialcraft_2:geothermal_generator";
const TERRAFORMER: &str = "inrustrialcraft_2:terraformer";
/// The blocks beside a machine in `Direction`'s order, with the face of each that is met.
const DISTRIBUTE: [([i32; 3], Direction); 6] = [
    ([-1, 0, 0], Direction::East),
    ([1, 0, 0], Direction::West),
    ([0, -1, 0], Direction::Up),
    ([0, 1, 0], Direction::Down),
    ([0, 0, -1], Direction::South),
    ([0, 0, 1], Direction::North),
];
/// The least slots of an inventory that takes a machine's drops: a furnace does not.
const DISTRIBUTE_SLOTS: usize = 6;
/// How long the rain of an irrigation blueprint lasts, in ticks: the shortest the game rolls.
const RAIN_TICKS: i32 = 12_000;

/// The world as the field machines see it, over the game of one tick. Reads of other blocks'
/// saved data go through the cell, since the game hands out its block entities mutably.
pub struct FieldWorld<'g, 'a> {
    game: RefCell<&'g mut Game<'a>>,
    /// The bodies the last `bodies_in` returned, by the index the machines hold them under.
    bodies: RefCell<Vec<EntityRef>>,
}

impl<'g, 'a> FieldWorld<'g, 'a> {
    pub fn new(game: &'g mut Game<'a>) -> Self {
        Self {
            game: RefCell::new(game),
            bodies: RefCell::new(Vec::new()),
        }
    }

    pub fn into_inner(self) -> &'g mut Game<'a> {
        self.game.into_inner()
    }
}

/// An engine item as the field code's stack (`ic2::Stack`).
pub fn seen(game: &Game, item: &ItemStack) -> Item {
    kit::seen(game, item)
}

/// The engine item of a field stack.
pub fn engine(game: &Game, stack: &Item) -> Option<ItemStack> {
    game.engine(&bridge::engine_stack(stack))
}

impl World for FieldWorld<'_, '_> {
    fn block_id(&self, pos: [i32; 3]) -> String {
        let game = self.game.borrow();
        if !game.is_loaded(pos) {
            return UNLOADED.into();
        }
        game.native_block(pos)
    }

    fn state(&self, pos: [i32; 3]) -> i32 {
        let game = self.game.borrow();
        game.native_block_property(pos, STATE)
            .and_then(|value| value.parse().ok())
            .unwrap_or(0)
    }

    fn set_block(&mut self, pos: [i32; 3], id: &str, state: i32) {
        let mut game = self.game.borrow_mut();
        // A fence that is only magnetized keeps its arms.
        let there = game.native_block(pos) == id;
        if !there {
            game.set_block(pos, id);
        }
        if there || state != 0 {
            game.native_set_block_property(pos, STATE, &state.to_string());
        }
    }

    fn hardness(&self, pos: [i32; 3]) -> f32 {
        let game = self.game.borrow();
        let state = game.level.block_state(&*game.host, pos);
        let hard = state.and_then(|state| game.host.block_states().destroy_speed(state));
        hard.unwrap_or(-1.0)
    }

    /// Approximation: the drill can harvest the block when it drops something with it.
    fn can_drill(&self, pos: [i32; 3], drill: &str) -> bool {
        let mut game = self.game.borrow_mut();
        !game.block_drops_with(pos, &kit::made(drill, 1)).is_empty()
    }

    /// Approximation of the `c:ores` tag: block ids ending in `_ore`, deepslate ores included.
    fn is_valuable(&self, pos: [i32; 3]) -> bool {
        self.block_id(pos).ends_with("_ore")
    }

    fn drops(&self, pos: [i32; 3], _fortune: i32) -> Vec<Item> {
        let mut game = self.game.borrow_mut();
        game.block_drops(pos).iter().map(bridge::stack).collect()
    }

    /// Nothing enchants an electric tool, so a drill has none.
    fn fortune(&self, _drill: &Item) -> i32 {
        0
    }

    fn liquid(&self, pos: [i32; 3]) -> Option<Fluid> {
        let game = self.game.borrow();
        let kind = match game.native_block(pos).as_str() {
            "minecraft:water" => Liquid::Water,
            "minecraft:lava" => Liquid::Lava,
            _ => return None,
        };
        let source = game.native_block_property(pos, "level").as_deref() == Some("0");
        Some(Fluid { kind, source })
    }

    fn is_solid(&self, pos: [i32; 3]) -> bool {
        explosives::solid(&self.game.borrow(), pos)
    }

    /// Approximation: the place is air, a liquid, grass or snow; the block id is not checked.
    fn can_place(&self, pos: [i32; 3], _id: &str) -> bool {
        let id = self.block_id(pos);
        matches!(
            id.as_str(),
            "minecraft:air" | "minecraft:snow" | "minecraft:short_grass" | "minecraft:tall_grass"
        ) || self.liquid(pos).is_some()
    }

    fn placeable_block(&self, item_id: &str) -> Option<String> {
        self.game
            .borrow()
            .is_block(item_id)
            .then(|| item_id.to_string())
    }

    fn min_y(&self) -> i32 {
        self.game.borrow().native_world_height().0
    }

    fn max_y(&self) -> i32 {
        self.game.borrow().native_world_height().1
    }

    fn powered(&self, pos: [i32; 3]) -> bool {
        self.game.borrow().native_neighbor_signal(pos) > 0
    }

    fn random(&mut self, n: u32) -> u32 {
        kit::roll(&mut self.game.borrow_mut(), n.max(1))
    }

    /// `StackUtil.distributeDrop`: into the inventories beside the machine, the rest on the ground.
    fn drop_items(&mut self, pos: [i32; 3], items: Vec<Item>) {
        let mut game = self.game.borrow_mut();
        let mut left: Vec<_> = items.iter().map(bridge::engine_stack).collect();
        for (step, side) in DISTRIBUTE {
            if left.is_empty() {
                return;
            }
            let beside = std::array::from_fn(|i| pos[i] + step[i]);
            if game.stored(beside).len() >= DISTRIBUTE_SLOTS {
                left = left
                    .into_iter()
                    .filter_map(|stack| game.native_insert_item(beside, side, stack))
                    .collect();
            }
        }
        for stack in left {
            game.pop_resource(pos, stack);
        }
    }

    fn bodies_in(&self, min: [f64; 3], max: [f64; 3]) -> Vec<Body> {
        let game = self.game.borrow_mut();
        let found = game
            .level
            .entities_in(game.host, min, max)
            .unwrap_or_default();
        let mut bodies = Vec::new();
        let mut held = Vec::new();
        for entity in found {
            let Some(pos) = entity.position(game.host) else {
                continue;
            };
            bodies.push(Body {
                id: held.len() as u64,
                pos,
                kind: weigh(&game, entity),
                has_rider: entity.is_passenger(&*game.host) == Some(true),
                // The coil shocks neither who wears the whole suit nor what does not live.
                hazmat: game
                    .host
                    .living(entity)
                    .is_none_or(|living| in_hazmat(&game, living)),
                height_offset: 0.0,
            });
            held.push(entity);
        }
        *self.bodies.borrow_mut() = held;
        bodies
    }

    fn damage(&mut self, id: u64, amount: i32) {
        let entity = self.bodies.borrow().get(id as usize).copied();
        let mut game = self.game.borrow_mut();
        if let Some(entity) = entity {
            entity.hurt(game.host, TESLA_DAMAGE, amount as f32, None, None);
        }
    }

    fn move_body(&mut self, id: u64, to: [f64; 3]) {
        let entity = self.bodies.borrow().get(id as usize).copied();
        if let Some(entity) = entity {
            entity.teleport_to(self.game.borrow_mut().host, to, None);
        }
    }

    fn chat(&mut self, _id: u64, text: &str) {
        self.game.borrow_mut().native_chat(text);
    }

    /// The far end is looked at in its own chunk, which is loaded for it.
    fn teleporter(&self, pos: [i32; 3]) -> Option<Teleporter> {
        let loaded = self.game.borrow().is_loaded(pos);
        if !loaded {
            let mut game = self.game.borrow_mut();
            game.level.load_chunk(game.host, [pos[0] >> 4, pos[2] >> 4]);
        }
        if self.block_id(pos) != TELEPORTER {
            return None;
        }
        let mut game = self.game.borrow_mut();
        game.native_with_mod_block_entity(pos, |entity| machine::load::<Teleporter>(&entity.nbt))
            .flatten()
    }

    fn set_teleporter(&mut self, pos: [i32; 3], teleporter: Teleporter) {
        let mut game = self.game.borrow_mut();
        game.native_with_mod_block_entity(pos, |entity| {
            machine::store(&mut entity.nbt, &teleporter)
        });
    }

    /// The pump's slots are the game's items, copied in; the pump's state is its saved data.
    fn pump(&self, pos: [i32; 3]) -> Option<field::miner::Pump> {
        if self.block_id(pos) != PUMP {
            return None;
        }
        let mut game = self.game.borrow_mut();
        let items = game.item_slots(pos);
        let mut pump = game
            .native_with_mod_block_entity(pos, |entity| {
                machine::load::<field::miner::Pump>(&entity.nbt)
            })
            .flatten()?;
        pump.cell = items
            .first()
            .and_then(Option::as_ref)
            .map(|item| seen(&game, item));
        Some(pump)
    }

    fn set_pump(&mut self, pos: [i32; 3], pump: field::miner::Pump) {
        let mut game = self.game.borrow_mut();
        let cell = pump.cell.as_ref().and_then(|stack| engine(&game, stack));
        game.set_item_slot(pos, 0, cell);
        game.native_with_mod_block_entity(pos, |entity| machine::store(&mut entity.nbt, &pump));
    }

    fn energy_source(&self, pos: [i32; 3], _teleporter: [i32; 3]) -> Option<i32> {
        let id = self.block_id(pos);
        if !matches!(
            id.as_str(),
            "inrustrialcraft_2:batbox" | "inrustrialcraft_2:mfe" | "inrustrialcraft_2:mfsu"
        ) {
            return None;
        }
        let mut game = self.game.borrow_mut();
        game.native_with_mod_block_entity(pos, |entity| eu::load(&entity.nbt).energy)
    }

    fn drain_source(&mut self, pos: [i32; 3], _teleporter: [i32; 3], amount: i32) {
        let mut game = self.game.borrow_mut();
        game.native_with_mod_block_entity(pos, |entity| {
            let mut buffer = eu::load(&entity.nbt);
            buffer.energy -= amount;
            eu::store(&mut entity.nbt, &buffer);
        });
    }

    /// Half of the lava it takes is lost, as in the original.
    fn geo_takes_lava(&mut self, pos: [i32; 3], amount: i32) -> Option<i32> {
        if self.block_id(pos) != GEOTHERMAL {
            return None;
        }
        let mut game = self.game.borrow_mut();
        game.native_with_mod_block_entity(pos, |entity| {
            let mut state = machine::load::<Generator>(&entity.nbt).unwrap_or_default();
            let taken = (MAX_LAVA - state.fuel).clamp(0, amount);
            state.fuel += taken / 2;
            machine::store(&mut entity.nbt, &state);
            amount - taken
        })
    }

    fn chest_has_bucket(&self, pos: [i32; 3]) -> bool {
        if self.block_id(pos) != "minecraft:chest" {
            return false;
        }
        let mut game = self.game.borrow_mut();
        let stored = game.stored(pos);
        let mut items = stored.iter().flatten();
        items.any(|item| game.item_id(item.item()) == "minecraft:bucket")
    }

    fn chest_fill_bucket(&mut self, pos: [i32; 3], filled: &str) -> bool {
        if self.block_id(pos) != "minecraft:chest" {
            return false;
        }
        let mut game = self.game.borrow_mut();
        let items = game.stored(pos);
        let slot = items.iter().position(|item| {
            item.as_ref()
                .is_some_and(|item| game.item_id(item.item()) == "minecraft:bucket")
        });
        let Some(slot) = slot else {
            return false;
        };
        let made = game.engine(&kit::made(filled, 1));
        game.set_item_slot(pos, slot as u32, made)
    }

    fn grow_sapling(&mut self, pos: [i32; 3]) {
        if self.block_id(pos) == OAK_SAPLING {
            self.grow(pos, "minecraft:oak");
        } else {
            let mut game = self.game.borrow_mut();
            game.level.bone_meal(game.host, pos);
        }
    }

    fn grow_mushroom(&mut self, pos: [i32; 3]) -> bool {
        match self.block_id(pos).as_str() {
            "minecraft:brown_mushroom" => self.grow(pos, "minecraft:huge_brown_mushroom"),
            "minecraft:red_mushroom" => self.grow(pos, "minecraft:huge_red_mushroom"),
            _ => false,
        }
    }

    /// The whole column, as biomes had no height.
    fn set_biome(&mut self, x: i32, z: i32, biome: &str) {
        let mut game = self.game.borrow_mut();
        let (bottom, top) = game.native_world_height();
        for y in (bottom..top).step_by(4) {
            game.level.set_biome(game.host, [x, y, z], biome);
        }
    }

    fn start_rain(&mut self) {
        let mut game = self.game.borrow_mut();
        game.level
            .set_weather(game.host, 0, RAIN_TICKS, true, false);
    }
}

impl FieldWorld<'_, '_> {
    /// Puts the feature where the plant is; the plant stays if there is no room.
    fn grow(&self, pos: [i32; 3], feature: &str) -> bool {
        let mut game = self.game.borrow_mut();
        let plant = game.native_block(pos);
        game.set_block(pos, "minecraft:air");
        let grown = matches!(game.level.place_feature(game.host, feature, pos), Ok(true));
        if !grown {
            game.set_block(pos, &plant);
        }
        grown
    }
}

fn fill(game: &Game, item: &ItemStack) -> f64 {
    let stack = kit::seen(game, item);
    f64::from(stack.count) / f64::from(stack.max_stack_size.max(1))
}

const WORN: [EquipmentSlot; 4] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];

/// What the teleporter weighs of an entity (`getWeightOf`), with who rides it.
fn weigh(game: &Game, entity: EntityRef) -> BodyKind {
    let host = &*game.host;
    if let Some(item) = host.item_entity(entity).and_then(|item| item.stack(host)) {
        return BodyKind::Item {
            fill: fill(game, &item),
        };
    }
    let kind = entity.kind(host);
    let kind = kind.map(|kind| kind.id(host).to_string());
    let kind = kind.unwrap_or_default();
    let mut stacks = Vec::new();
    if let Some(living) = host.living(entity) {
        stacks.extend(WORN.iter().filter_map(|&slot| living.equipment(host, slot)));
        if kind == "minecraft:player" {
            let player = entity.known_uuid(host).and_then(|uuid| host.player(uuid));
            let carried = player.and_then(|player| player.inventory(host));
            stacks.extend(carried.unwrap_or_default());
        } else {
            stacks.extend(living.equipment(host, EquipmentSlot::MainHand));
        }
    }
    let mut stack_fills: Vec<f64> = stacks.iter().map(|item| fill(game, item)).collect();
    // A rider's weight is counted in hundreds, like a full stack.
    for rider in entity.passengers(host).unwrap_or_default() {
        stack_fills.push(f64::from(weight_of(&weigh(game, rider))) / 100.0);
    }
    if kind == "minecraft:player" {
        return BodyKind::Player { stack_fills };
    }
    BodyKind::Living {
        class_weight: class_weight(host, &kind),
        stack_fills,
    }
}

fn class_weight(host: &dyn Host, kind: &str) -> i32 {
    const WALKERS: [&str; 6] = [
        "minecraft:villager",
        "minecraft:wandering_trader",
        "minecraft:iron_golem",
        "minecraft:snow_golem",
        "minecraft:copper_golem",
        "minecraft:shulker",
    ];
    match kind {
        "minecraft:ghast" => 2500,
        "minecraft:ender_dragon" => 10_000,
        // These never were `EntityCreature`s.
        "minecraft:slime" | "minecraft:magma_cube" | "minecraft:phantom" => 0,
        _ if host.entity_type_is_animal(kind)
            || kind.ends_with("minecart")
            || kind.ends_with("_boat")
            || kind.ends_with("_raft") =>
        {
            100
        }
        _ if host.entity_type_is_enemy(kind) || WALKERS.contains(&kind) => 500,
        _ => 0,
    }
}

pub fn in_hazmat(game: &Game, living: LivingRef) -> bool {
    const SUIT: [&str; 4] = [
        "inrustrialcraft_2:scuba_helmet",
        "inrustrialcraft_2:hazmat_suit",
        "inrustrialcraft_2:hazmat_suit_leggings",
        "inrustrialcraft_2:rubber_boots",
    ];
    WORN.iter().zip(SUIT).all(|(&slot, piece)| {
        let worn = living.equipment(&*game.host, slot);
        worn.is_some_and(|worn| game.item_id(worn.item()) == piece)
    })
}

/// `ejectBlueprint`: the blueprint falls out of the terraformer; whether there was one.
pub fn eject(game: &mut Game, pos: [i32; 3]) -> bool {
    let Some(blueprint) = game.item_slots(pos).into_iter().next().flatten() else {
        return false;
    };
    let blueprint = bridge::engine_stack(&seen(game, &blueprint));
    game.set_item_slot(pos, 0, None);
    game.pop_resource(pos, blueprint);
    true
}

/// A blueprint in the hand goes into the terraformer, and the one in it comes out.
struct Terra;

#[mod_api::horizon_part]
impl BlockPart for Terra {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let game = Game::new(host)?;
        let id = game.item_id(held.item());
        if !takes(&id) {
            return None;
        }
        let mut game = game.with_player(event.click.player, Some(held));
        let pos = event.click.pos;
        eject(&mut game, pos);
        let blueprint = game.engine(&kit::made(&id, 1));
        game.set_item_slot(pos, 0, blueprint);
        game.consume_held();
        Some(InteractionResult::Success)
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Magnetizer,
    Tesla,
    Terraformer,
}

impl Kind {
    const ALL: [(&'static str, Kind); 3] = [
        ("magnetizer", Kind::Magnetizer),
        ("tesla_coil", Kind::Tesla),
        ("terraformer", Kind::Terraformer),
    ];

    /// The buffer of the block: capacity, input and what a packet over the capacity still takes.
    fn buffer(self) -> Buffer {
        let (capacity, max_in, over) = match self {
            Kind::Magnetizer => (
                field::teleporter::MAGNET_CAPACITY,
                field::teleporter::MAGNET_MAX_INPUT,
                31,
            ),
            Kind::Tesla => (
                field::teleporter::TESLA_CAPACITY,
                field::teleporter::TESLA_MAX_INPUT,
                127,
            ),
            Kind::Terraformer => (
                field::terraformer::TERRA_CAPACITY,
                field::terraformer::TERRA_MAX_INPUT,
                0,
            ),
        };
        Buffer {
            energy: 0,
            capacity,
            max_in,
            over,
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in Kind::ALL {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, FieldBlock(kind)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        eu::joins(r, &entity, eu::everywhere);
        if matches!(kind, Kind::Terraformer) {
            kit::container(r, name, 1, [&[0], &[0], &[0]]);
            let block = r.block_key(TERRAFORMER);
            r.block_part(block, Terra);
        }
    }
}

/// Whether the terraformer's slot takes the item: blueprints only.
pub fn takes(id: &str) -> bool {
    id.starts_with("inrustrialcraft_2:tfbp_")
}

struct FieldBlock(Kind);

#[mod_api::horizon_part]
impl BlockPart for FieldBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for FieldBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        eu::store(&mut nbt, &self.0.buffer());
        Some(nbt)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let kind = self.0;
        kit::ticked(host, event, |game, pos, entity| {
            tick(game, pos, entity, kind)
        });
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        if !matches!(self.0, Kind::Terraformer) {
            return;
        }
        let state = host.block_state_string(event.state);
        let active = state.is_some_and(|state| state.contains("active=true"));
        kit::hum(
            host,
            event.pos,
            active,
            "terraformers.terraformer_genericloop",
        );
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let mut buffer = eu::load(&entity.nbt);
    let fresh = kind.buffer();
    buffer.capacity = fresh.capacity;
    buffer.max_in = fresh.max_in;
    buffer.over = fresh.over;
    let mut world = FieldWorld::new(game);
    match kind {
        Kind::Magnetizer => {
            let mut state = machine::load::<Magnetizer>(&entity.nbt).unwrap_or_default();
            state.tick(&mut world, pos, &mut buffer.energy);
            machine::store(&mut entity.nbt, &state);
        }
        Kind::Tesla => {
            let mut state = machine::load::<Tesla>(&entity.nbt).unwrap_or_default();
            state.tick(&mut world, pos, &mut buffer.energy);
            machine::store(&mut entity.nbt, &state);
        }
        Kind::Terraformer => {
            let mut state = machine::load::<Terraformer>(&entity.nbt).unwrap_or_default();
            let game = world.game.borrow();
            state.blueprint = entity
                .items
                .first()
                .and_then(Option::as_ref)
                .map(|item| seen(&game, item));
            drop(game);
            let active = state.tick(&mut world, pos, &mut buffer.energy);
            let game = world.into_inner();
            kit::set_active(game, pos, active);
            machine::store(&mut entity.nbt, &state);
            eu::store(&mut entity.nbt, &buffer);
            entity.data = vec![kit::scaled(buffer.energy, buffer.capacity, 14)];
            return;
        }
    }
    eu::store(&mut entity.nbt, &buffer);
    entity.data = vec![kit::scaled(buffer.energy, buffer.capacity, 14)];
}
