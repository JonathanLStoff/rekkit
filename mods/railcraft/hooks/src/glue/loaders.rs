//! Railcraft's loaders, unloaders and cart dispensers on the engine. The rules in `rail::loader` decide;
//! this file reads the chests beside a machine, the minecart on its side, and the machine's own slots,
//! tank and energy, then writes back only what the rules changed.

use super::owner;
use super::{carts, id, machines, screens};
use mod_api::*;
use rail::factory::{Pile, Slot};
use rail::loader::{
    self, Battery, Cart, CartDispenser, Chests, Containers, EnergyCart, EnergyLoader,
    EnergyUnloader, Filter, FluidPorts, FluidTank, Front, Inv, ItemLoader, ItemUnloader,
    LiquidLoader, LiquidUnloader, Mode, Out, TrainDispenser, Upgrades,
};
use rekkit_core::fluid::{FluidStack, FluidTank as Store};
use rekkit_core::side::Direction as Side;
use rekkit_hooks::eu::{EU, EuTile};
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, bridge, eu, game, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const SIDES: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

/// The loader and dispenser blocks, with the rules each one runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    ItemLoad { advanced: bool },
    ItemUnload { advanced: bool },
    LiquidLoad,
    LiquidUnload,
    EnergyLoad,
    EnergyUnload,
    CartDispense,
    TrainDispense,
}

impl Kind {
    const ALL: [(&'static str, Kind); 10] = [
        ("loader_item", Kind::ItemLoad { advanced: false }),
        ("loader_item_advanced", Kind::ItemLoad { advanced: true }),
        ("unloader_item", Kind::ItemUnload { advanced: false }),
        (
            "unloader_item_advanced",
            Kind::ItemUnload { advanced: true },
        ),
        ("loader_liquid", Kind::LiquidLoad),
        ("unloader_liquid", Kind::LiquidUnload),
        ("loader_energy", Kind::EnergyLoad),
        ("unloader_energy", Kind::EnergyUnload),
        ("dispenser_cart", Kind::CartDispense),
        ("dispenser_train", Kind::TrainDispense),
    ];

    /// Slots of the machine's own inventory.
    fn slots(self) -> usize {
        match self {
            Kind::ItemLoad { .. } | Kind::ItemUnload { .. } => loader::BUFFER_SLOTS,
            Kind::LiquidLoad | Kind::LiquidUnload => loader::LIQUID_SLOTS,
            Kind::EnergyLoad | Kind::EnergyUnload => 6,
            Kind::CartDispense => loader::DISPENSER_SLOTS,
            Kind::TrainDispense => loader::TRAIN_BUFFER_SLOTS,
        }
    }

    /// The screen's sheet (`glue/screens.rs`), for the kinds that have one.
    fn sheet_block(self) -> Option<&'static str> {
        match self {
            Kind::ItemLoad { .. } => Some("loader_item"),
            Kind::ItemUnload { .. } => Some("unloader_item"),
            Kind::CartDispense => Some("dispenser_cart"),
            Kind::TrainDispense => Some("dispenser_train"),
            Kind::LiquidLoad => Some("loader_liquid"),
            Kind::LiquidUnload => Some("unloader_liquid"),
            Kind::EnergyLoad => Some("loader_energy"),
            Kind::EnergyUnload => Some("unloader_energy"),
        }
    }

    /// The side the cart is on when the block's facing does not say: the base loaders are fixed.
    fn fixed_side(self) -> Option<Direction> {
        match self {
            Kind::ItemLoad { advanced: false } | Kind::LiquidLoad => Some(Direction::Down),
            Kind::ItemUnload { advanced: false } | Kind::LiquidUnload => Some(Direction::Up),
            _ => None,
        }
    }

    /// How far a cart may be from the cell and still count (the sensitivity of `getMinecartOnSide`).
    fn reach(self) -> f32 {
        match self {
            Kind::CartDispense | Kind::TrainDispense => 0.0,
            Kind::LiquidLoad | Kind::LiquidUnload => loader::LIQUID_REACH,
            _ => loader::ITEM_REACH,
        }
    }
}

/// What a machine keeps in its block entity's saved data, one field for each rule set.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    item_load: ItemLoader,
    item_unload: ItemUnloader,
    liquid_load: LiquidLoader,
    liquid_unload: LiquidUnloader,
    energy_load: EnergyLoader,
    energy_unload: EnergyUnloader,
    cart: CartDispenser,
    train: TrainDispenser,
    /// The EU in the buffer of an energy loader or unloader.
    energy: f32,
    /// The upgrades counted from the slots on the last tick; the EU side reads them.
    up: Upgrades,
    /// The last cart a train dispenser spawned, to link the next one to.
    last: Option<u128>,
}

fn step(pos: [i32; 3], side: Direction) -> [i32; 3] {
    let [x, y, z] = pos;
    match side {
        Direction::Down => [x, y - 1, z],
        Direction::Up => [x, y + 1, z],
        Direction::North => [x, y, z - 1],
        Direction::South => [x, y, z + 1],
        Direction::West => [x - 1, y, z],
        Direction::East => [x + 1, y, z],
    }
}

fn opposite(side: Direction) -> Direction {
    match side {
        Direction::Down => Direction::Up,
        Direction::Up => Direction::Down,
        Direction::North => Direction::South,
        Direction::South => Direction::North,
        Direction::West => Direction::East,
        Direction::East => Direction::West,
    }
}

/// The core side for a face, which `eu::tile` takes.
fn core_side(face: Direction) -> Option<Side> {
    Side::ALL.into_iter().find(|&s| game::face(s) == face)
}

fn direction_of(name: &str) -> Option<Direction> {
    Some(match name {
        "down" => Direction::Down,
        "up" => Direction::Up,
        "north" => Direction::North,
        "south" => Direction::South,
        "west" => Direction::West,
        "east" => Direction::East,
        _ => return None,
    })
}

/// The side the block faces: its `facing` state, north when it has none.
fn facing(game: &Game, pos: [i32; 3]) -> Direction {
    game.native_block_property(pos, "facing")
        .as_deref()
        .and_then(direction_of)
        .unwrap_or(Direction::North)
}

/// The side the cart is on for this machine.
fn cart_side(game: &Game, pos: [i32; 3], kind: Kind) -> Direction {
    kind.fixed_side().unwrap_or_else(|| facing(game, pos))
}

/// Whether a block is an item loader or unloader, which an item loader does not take from.
fn is_item_loader(block: &str) -> bool {
    block.contains("loader_item") || block.contains("unloader_item")
}

/// The minecart item a cart of this kind is (`getCartItem`); None for kinds not in vanilla.
fn cart_item(kind: MinecartKind) -> Option<&'static str> {
    Some(match kind {
        MinecartKind::Rideable => "minecraft:minecart",
        MinecartKind::Chest => "minecraft:chest_minecart",
        MinecartKind::Furnace => "minecraft:furnace_minecart",
        MinecartKind::Tnt => "minecraft:tnt_minecart",
        MinecartKind::Hopper => "minecraft:hopper_minecart",
        MinecartKind::CommandBlock => "minecraft:command_block_minecart",
        _ => return None,
    })
}

/// The entity kind a minecart item spawns as; None for items that are not vanilla carts.
fn cart_kind(item: &str) -> Option<&'static str> {
    Some(match item {
        "minecraft:minecart" => "minecraft:minecart",
        "minecraft:chest_minecart" => "minecraft:chest_minecart",
        "minecraft:furnace_minecart" => "minecraft:furnace_minecart",
        "minecraft:tnt_minecart" => "minecraft:tnt_minecart",
        "minecraft:hopper_minecart" => "minecraft:hopper_minecart",
        "minecraft:command_block_minecart" => "minecraft:command_block_minecart",
        _ => return None,
    })
}

fn pile_of(game: &Game, stack: &Stack) -> Pile {
    Pile {
        id: stack.item.clone(),
        count: stack.count,
        most: machines::stack_size(game, &stack.item),
        extra: stack.extra.clone(),
    }
}

fn stack_of(pile: &Pile) -> Stack {
    Stack {
        item: pile.id.clone(),
        count: pile.count,
        damage: 0,
        extra: pile.extra.clone(),
    }
}

/// The first minecart within `reach` of the cell's faces (`getMinecartOnSide`).
fn cart_at(game: &mut Game, cell: [i32; 3], reach: f32) -> Option<EntityRef> {
    let r = f64::from(reach);
    let min = cell.map(|v| f64::from(v) + r);
    let max = cell.map(|v| f64::from(v) + 1.0 - r);
    let found = game.level.entities_in(&*game.host, min, max)?;
    found.into_iter().find(|e| game.host.minecart(*e).is_some())
}

/// The item a cart is, when it is a vanilla one.
fn cart_item_of(game: &mut Game, entity: EntityRef) -> Option<String> {
    let cart = game.host.minecart(entity)?;
    let kind = cart.kind(&*game.host)?;
    cart_item(kind).map(str::to_string)
}

/// A minecart as the rules read it.
struct View {
    item: String,
    slow: bool,
    powered: bool,
    slots: Vec<Slot>,
    tank: Option<FluidTank>,
    energy: Option<EnergyCart>,
}

impl Cart for View {
    fn item(&self) -> &str {
        &self.item
    }

    fn slow(&self) -> bool {
        self.slow
    }

    fn powered(&self) -> bool {
        self.powered
    }

    fn slots(&mut self) -> &mut [Slot] {
        &mut self.slots
    }

    fn tank(&mut self) -> Option<&mut FluidTank> {
        self.tank.as_mut()
    }

    fn energy(&mut self) -> Option<&mut EnergyCart> {
        self.energy.as_mut()
    }
}

/// The tank of a tank cart, from the cart's own kind data (`cart_kinds`).
fn cart_tank(host: &mut dyn ServerHost, cart: EntityRef) -> Option<FluidTank> {
    super::cart_kinds::tank(host, cart)
}

/// The store of an energy cart, from the cart's own kind data (`cart_kinds`).
fn cart_energy(host: &mut dyn ServerHost, cart: EntityRef) -> Option<EnergyCart> {
    super::cart_kinds::energy(host, cart)
}

/// A minecart's inventory, one slot per entry, as piles.
fn cart_slots(game: &mut Game, entity: EntityRef) -> Vec<Slot> {
    let Some(items) = entity.capability(game.host, &ENTITY_ITEMS, ()) else {
        return Vec::new();
    };
    let size = items.size(game.host);
    let mut out = Vec::new();
    for slot in 0..size {
        let count = items.amount(game.host, slot);
        let stack = items
            .resource(game.host, slot)
            .filter(|_| count > 0)
            .and_then(|r| r.to_stack(count))
            .map(|s| game.stack(&s));
        out.push(stack.map(|s| pile_of(game, &s)));
    }
    out
}

/// Reads the minecart at `entity` for the rules.
fn view(game: &mut Game, entity: EntityRef) -> View {
    let cart = game.host.minecart(entity);
    let item = cart
        .as_ref()
        .and_then(|cart| cart.kind(&*game.host))
        .and_then(cart_item)
        .unwrap_or_default()
        .to_string();
    let powered = cart
        .as_ref()
        .and_then(|cart| cart.fuel(&*game.host))
        .is_some_and(|fuel| fuel > 0);
    let slow = entity
        .velocity(&*game.host)
        .is_none_or(|v| v[0].hypot(v[2]) < f64::from(loader::SLOW));
    View {
        item,
        slow,
        powered,
        slots: cart_slots(game, entity),
        tank: cart_tank(game.host, entity),
        energy: cart_energy(game.host, entity),
    }
}

/// Writes the slots of a minecart that the rules changed, each in one transaction: what the slot held
/// comes out and what it holds now goes in. False, with nothing changed, when the engine refuses.
fn commit_cart(game: &mut Game, entity: EntityRef, before: &[Slot], after: &[Slot]) -> bool {
    let Some(items) = entity.capability(game.host, &ENTITY_ITEMS, ()) else {
        return false;
    };
    let mut ok = true;
    for (i, (was, now)) in before.iter().zip(after).enumerate() {
        if was == now {
            continue;
        }
        let made = now.as_ref().and_then(|p| game.engine(&stack_of(p)));
        let done = game.host.transaction(|host, tx| {
            let held = items.amount(host, i);
            if held > 0 {
                let Some(old) = items.resource(host, i) else {
                    return Err(());
                };
                if items.extract(host, tx, i, &old, held) != held {
                    return Err(());
                }
            }
            if let Some(made) = &made {
                let n = made.count();
                if items.insert(host, tx, i, &ItemResource::of(made), n) != n {
                    return Err(());
                }
            }
            Ok(())
        });
        ok &= done.is_ok();
    }
    ok
}

/// The inventories beside a machine as one list of slots, and where each slot is.
struct Beside {
    at: Vec<([i32; 3], Direction, usize)>,
    before: Vec<Slot>,
}

fn beside(game: &mut Game, pos: [i32; 3]) -> Beside {
    let mut out = Beside {
        at: Vec::new(),
        before: Vec::new(),
    };
    for side in SIDES {
        let at = step(pos, side);
        if is_item_loader(&game.native_block(at)) {
            continue;
        }
        let there = opposite(side);
        let Some(views) = game.native_container_slots(at, there) else {
            continue;
        };
        for slot in views {
            let pile = slot.stack.as_ref().map(|s| pile_of(game, s));
            out.at.push((at, there, slot.slot));
            out.before.push(pile);
        }
    }
    out
}

/// Writes the neighbours' slots that the rules changed, one slot at a time.
fn commit_beside(game: &mut Game, beside: &Beside, after: &[Slot]) {
    for ((at, side, slot), (was, now)) in beside.at.iter().zip(beside.before.iter().zip(after)) {
        if was == now {
            continue;
        }
        let made = now.as_ref().and_then(|p| game.engine(&stack_of(p)));
        if !game.set_item_slot(*at, *slot as u32, made) {
            log::error!("a chest at {at:?} ({side:?}) kept its item: slot {slot} was not written");
        }
    }
}

/// Drops what the rules ejected at the machine.
fn eject(game: &mut Game, pos: [i32; 3], out: &Out) {
    for pile in &out.eject {
        game.pop_resource(pos, stack_of(pile));
    }
}

/// Sets the block's redstone out when the rules changed it.
fn redstone_out(game: &mut Game, pos: [i32; 3], out: &Out) {
    if let Some(on) = out.powered {
        let text = if on { "true" } else { "false" };
        if game.native_block_property(pos, "powered").as_deref() != Some(text) {
            game.native_set_block_property(pos, "powered", text);
            game.native_update_signal_neighbors(pos);
        }
    }
}

/// Puts a minecart item out as a cart at `cell`. None when the engine refuses it.
fn summon(game: &mut Game, cell: [i32; 3], one: &Pile) -> Option<EntityRef> {
    let kind = cart_kind(&one.id)?;
    let [x, y, z] = cell;
    let at = [
        f64::from(x) + 0.5,
        f64::from(y) + 0.0625,
        f64::from(z) + 0.5,
    ];
    let dimension = game.host.dimension();
    let made = game.host.summon(dimension, kind, at, Compound::default())?;
    game.host.entity(made)
}

/// The item loader and unloader. The cart's slots, the chests beside and the machine's own buffer
/// change together: when the cart refuses its part, nothing is written.
fn tick_items(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind, kept: &mut Kept) {
    let n = kind.slots();
    let cell = step(pos, cart_side(game, pos, kind));
    let mut cart = cart_at(game, cell, kind.reach()).map(|e| {
        let id = e.uuid(game.host).unwrap_or(0);
        (e, id, view(game, e))
    });
    let mut buffer = machines::piles(game, &entity.items[..n]);
    let before_buffer = buffer.clone();
    let beside = beside(game, pos);
    let mut flat = beside.before.clone();
    let cart_before = cart
        .as_ref()
        .map(|(_, _, v)| v.slots.clone())
        .unwrap_or_default();
    let out = {
        let pair = cart.as_mut().map(|(_, id, v)| (*id, v as &mut dyn Cart));
        let mut chests = Inv(&mut flat);
        match kind {
            Kind::ItemLoad { .. } => kept.item_load.tick(&mut buffer, &mut chests, pair),
            _ => kept.item_unload.tick(&mut buffer, &mut chests, pair),
        }
    };
    if let Some((e, _, v)) = &cart
        && !commit_cart(game, *e, &cart_before, &v.slots)
    {
        return;
    }
    commit_beside(game, &beside, &flat);
    machines::write_back(game, &before_buffer, &buffer, &mut entity.items[..n]);
    eject(game, pos, &out);
    redstone_out(game, pos, &out);
}

/// The tank the machine holds: the liquid it really holds, and how much.
fn read_tank(nbt: &Compound, capacity: f32) -> FluidTank {
    let held = machine::tank(nbt, 0, capacity as u32);
    FluidTank {
        liquid: held.fluid_id().map(str::to_string),
        amount: held.amount_mb() as f32,
        capacity,
    }
}

/// Writes the tank back as the liquid it holds. Nothing is written as a liquid it does not hold.
fn write_tank(nbt: &mut Compound, tank: &FluidTank) {
    let mut store = Store::new(tank.capacity as u32);
    let amount = tank.amount.round() as u32;
    if let Some(liquid) = &tank.liquid
        && amount > 0
    {
        store.contents = Some(FluidStack::new(liquid, amount));
    }
    machine::set_tanks(nbt, &[&store]);
}

/// The fluid containers the liquid machines fill and empty: full item, liquid, amount, empty item.
const CONTAINERS: [(&str, &str, f32, &str); 3] = [
    (
        "minecraft:water_bucket",
        "minecraft:water",
        1000.0,
        "minecraft:bucket",
    ),
    (
        "minecraft:lava_bucket",
        "minecraft:lava",
        1000.0,
        "minecraft:bucket",
    ),
    (
        "railcraft:creosote_bucket",
        "railcraft:creosote",
        1000.0,
        "minecraft:bucket",
    ),
];

/// Stack sizes of the bucket items (empty 16, full 1).
const EMPTY_BUCKET_MOST: u32 = 16;
const FULL_BUCKET_MOST: u32 = 1;

struct Liquids;

impl Containers for Liquids {
    fn is_container(&self, id: &str) -> bool {
        CONTAINERS.iter().any(|row| row.0 == id || row.3 == id)
    }

    fn emptied(&self, id: &str) -> Option<(String, f32, Pile)> {
        let row = CONTAINERS.iter().find(|row| row.0 == id)?;
        let empty = Pile {
            id: row.3.to_string(),
            count: 1,
            most: EMPTY_BUCKET_MOST,
            extra: None,
        };
        Some((row.1.to_string(), row.2, empty))
    }

    fn filled(&self, id: &str, liquid: &str) -> Option<(f32, Pile)> {
        let row = CONTAINERS
            .iter()
            .find(|row| row.3 == id && row.1 == liquid)?;
        let full = Pile {
            id: row.0.to_string(),
            count: 1,
            most: FULL_BUCKET_MOST,
            extra: None,
        };
        Some((row.2, full))
    }
}

/// The liquid loader and unloader: the tank, the two container slots, and the arm or the pipe below.
fn tick_liquid(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    kind: Kind,
    kept: &mut Kept,
    clock: u64,
) {
    let n = kind.slots();
    let loads = matches!(kind, Kind::LiquidLoad);
    let mut tank = read_tank(&entity.nbt, loader::LIQUID_TANK);
    let mut buffer = machines::piles(game, &entity.items[..n]);
    let before_buffer = buffer.clone();
    if loads {
        // Each neighbouring tank gives up to a tick's rate, when it holds the liquid this tank holds.
        for side in SIDES {
            let at = step(pos, side);
            let there = opposite(side);
            let Some((liquid, mb)) = game.drain_fluid(at, there, loader::LIQUID_PULL as u32, false)
            else {
                continue;
            };
            let room = (tank.capacity - tank.amount).max(0.0) as u32;
            if tank.liquid.as_deref().is_some_and(|l| l != liquid) || mb == 0 || room == 0 {
                continue;
            }
            if let Some((got_liquid, got)) = game.drain_fluid(at, there, mb.min(room), true)
                && got_liquid == liquid
            {
                tank.amount += got as f32;
                tank.liquid = Some(liquid);
            }
        }
    }
    let cell = step(
        pos,
        if loads {
            Direction::Down
        } else {
            Direction::Up
        },
    );
    let mut needs_pipe = false;
    let mut cart = cart_at(game, cell, kind.reach());
    if cart.is_none() && loads {
        cart = cart_at(game, step(cell, Direction::Down), kind.reach());
        needs_pipe = cart.is_some();
    }
    let mut seen = cart.map(|e| {
        let id = e.uuid(game.host).unwrap_or(0);
        (e, id, view(game, e))
    });
    let cart_before = seen
        .as_ref()
        .map(|(_, _, v)| v.slots.clone())
        .unwrap_or_default();
    let tank_before = seen.as_ref().and_then(|(_, _, v)| v.tank.clone());
    let containers = Liquids;
    let out = {
        let pair = seen.as_mut().map(|(_, id, v)| (*id, v as &mut dyn Cart));
        let ports = FluidPorts {
            tank: &mut tank,
            slots: &mut buffer,
            others: &mut [],
            containers: &containers,
        };
        if loads {
            kept.liquid_load.tick(clock, ports, pair, needs_pipe)
        } else {
            kept.liquid_unload.tick(clock, ports, pair)
        }
    };
    if let Some((e, _, v)) = &seen {
        // The cart's tank first: when it refuses, nothing moves.
        if let Some(store) = &v.tank
            && !super::cart_kinds::set_tank(game.host, *e, store)
        {
            return;
        }
        if !commit_cart(game, *e, &cart_before, &v.slots) {
            if let Some(store) = &tank_before {
                super::cart_kinds::set_tank(game.host, *e, store);
            }
            return;
        }
    }
    if !loads {
        // The unloader pushes its tank into every face but up, a tick's rate on each.
        for side in SIDES.into_iter().filter(|&s| s != Direction::Up) {
            let Some(liquid) = tank.liquid.clone() else {
                break;
            };
            let at = step(pos, side);
            let want = (loader::LIQUID_PUSH as u32).min(tank.amount as u32);
            let taken = game.fill_fluid(at, opposite(side), &liquid, want, false);
            if taken > 0 {
                game.fill_fluid(at, opposite(side), &liquid, taken, true);
                tank.amount -= taken as f32;
                if tank.amount <= 0.0 {
                    tank.liquid = None;
                    tank.amount = 0.0;
                }
            }
        }
    }
    machines::write_back(game, &before_buffer, &buffer, &mut entity.items[..n]);
    write_tank(&mut entity.nbt, &tank);
    eject(game, pos, &out);
    redstone_out(game, pos, &out);
    // The gauge's fluid id and height, then the arm's pipe and filling.
    let height = (tank.amount / tank.capacity * 47.0).clamp(0.0, 47.0) as i32;
    entity.data = vec![
        fluid_id(tank.liquid.as_deref()),
        height,
        (kept.liquid_load.pipe * 100.0).round() as i32,
        i32::from(kept.liquid_load.filling),
    ];
}

/// The EU an electric item holds in its custom data. No electric item is in the port's table yet, so
/// `battery` says none and the slots stay as they are.
fn battery(_: &ItemStack) -> Option<Battery> {
    None
}

fn held(item: &ItemStack) -> f32 {
    bridge::custom_data(item)
        .get("charge")
        .and_then(|text| text.parse().ok())
        .unwrap_or(0.0)
}

fn set_held(item: &mut ItemStack, eu: f32) {
    let entry = HashMap::from([("charge".to_string(), eu.to_string())]);
    bridge::set_custom_data(item, &entry, None);
}

/// An upgrade in the energy machine's slots 2 to 5, by the item's path name.
fn upgrade_of(id: &str) -> Option<loader::Upgrade> {
    Some(match id {
        "inrustrialcraft_2:transformer_upgrade" => loader::Upgrade::Transformer,
        "inrustrialcraft_2:lapotron_crystal" => loader::Upgrade::Lapotron,
        "inrustrialcraft_2:energy_storage_upgrade" => loader::Upgrade::Storage,
        "inrustrialcraft_2:overclocker_upgrade" => loader::Upgrade::Overclock,
        _ => return None,
    })
}

/// The energy loader and unloader: the buffer, the charge and discharge slots, and the cart on the facing
/// side. An unloader then pushes its buffer into the EU machines beside it, but not its facing side.
fn tick_energy(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind, kept: &mut Kept) {
    let up = Upgrades::tally(&machines::piles(game, &entity.items[2..6]), &upgrade_of);
    kept.up = up;
    if let Some(item) = entity.items[0].as_mut()
        && let Some(spec) = battery(item)
    {
        let mut stored = held(item);
        loader::charge_item(&mut kept.energy, &mut stored, spec, up.tier());
        set_held(item, stored);
    }
    if let Some(item) = entity.items[1].as_mut()
        && let Some(spec) = battery(item)
    {
        let mut stored = held(item);
        loader::discharge_item(
            &mut kept.energy,
            up.capacity(),
            &mut stored,
            spec,
            up.tier(),
        );
        set_held(item, stored);
    }
    let face = facing(game, pos);
    let cell = step(pos, face);
    let energy_before = kept.energy;
    let mut seen = cart_at(game, cell, loader::ITEM_REACH).map(|e| {
        let id = e.uuid(game.host).unwrap_or(0);
        (e, id, view(game, e))
    });
    let out = {
        let pair = seen.as_mut().map(|(_, id, v)| (*id, v as &mut dyn Cart));
        if matches!(kind, Kind::EnergyLoad) {
            kept.energy_load.tick(&mut kept.energy, &up, pair)
        } else {
            kept.energy_unload.tick(&mut kept.energy, &up, pair)
        }
    };
    if let Some((e, _, v)) = &seen
        && let Some(store) = &v.energy
        && !super::cart_kinds::set_energy(game.host, *e, store)
    {
        // The cart refused: the buffer keeps what it had.
        kept.energy = energy_before;
        return;
    }
    eject(game, pos, &out);
    redstone_out(game, pos, &out);
    let cap = up.capacity();
    let bar = (kept.energy / cap * 24.0).clamp(0.0, 24.0) as i32;
    entity.data = vec![kept.energy as i32, cap as i32, 0, bar];
    if matches!(kind, Kind::EnergyUnload) {
        let mut packet = kept.energy.min(up.packet()) as i32;
        for side in SIDES.into_iter().filter(|&s| s != face) {
            if packet <= 0 {
                break;
            }
            let at = step(pos, side);
            let Some(there) = core_side(opposite(side)) else {
                continue;
            };
            let Some(tile) = eu::tile(game, at, there) else {
                continue;
            };
            if !tile.takes(game.host) {
                continue;
            }
            let demand = tile.demand(game.host).min(packet);
            if demand <= 0 {
                continue;
            }
            let left = tile.inject(game.host, demand);
            let given = demand - left;
            kept.energy -= given as f32;
            packet -= given;
        }
    }
}

/// The cart dispenser: throws out the non-cart items, places the first minecart item, or picks up the
/// cart in front. A cart the engine refuses keeps its item in the slot.
fn tick_cart_dispenser(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kept: &mut Kept) {
    let front = step(pos, facing(game, pos));
    let redstone = game.native_neighbor_signal(pos) > 0;
    let found = cart_at(game, front, 0.0);
    let front_state = match found {
        None => Front::Empty,
        Some(e) => match cart_item_of(game, e) {
            Some(item) => Front::Cart(Pile {
                count: 1,
                most: machines::stack_size(game, &item),
                id: item,
                extra: None,
            }),
            // A cart this port does not know: nothing is done with it.
            None => return,
        },
    };
    let n = loader::DISPENSER_SLOTS;
    let mut slots = machines::piles(game, &entity.items[..n]);
    let before = slots.clone();
    let out = kept.cart.tick(redstone, &mut slots, front_state, &|item| {
        cart_kind(item).is_some()
    });
    if let Some(one) = out.place.clone()
        && summon(game, front, &one).is_none()
    {
        Inv(&mut slots).put(&one);
    }
    if out.pick_up
        && let Some(e) = found
    {
        let cart = view(game, e);
        for pile in cart.slots.iter().flatten() {
            game.pop_resource(front, stack_of(pile));
        }
        carts::unlink(game.host, e);
        e.discard(game.host);
    }
    machines::write_back(game, &before, &slots, &mut entity.items[..n]);
    eject(game, pos, &out);
}

/// The train dispenser: spawns the pattern's carts into one train, a cart every few ticks.
fn tick_train(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kept: &mut Kept, clock: u64) {
    let front = step(pos, facing(game, pos));
    let redstone = game.native_neighbor_signal(pos) > 0;
    let front_free = cart_at(game, front, 0.0).is_none();
    let n = loader::TRAIN_BUFFER_SLOTS;
    let mut slots = machines::piles(game, &entity.items[..n]);
    let before = slots.clone();
    let out = kept
        .train
        .tick(clock, redstone, &mut slots, front_free, &|want, item| {
            want == item
        });
    if let Some(one) = out.place.clone() {
        let spawned = summon(game, front, &one);
        kept.train.placed(spawned.is_some(), &mut slots, one);
        if let Some(new) = spawned {
            if out.link
                && let Some(prev) = kept
                    .last
                    .and_then(|uuid| game.host.entity_by_uuid(EntityUuid(uuid)))
            {
                carts::link(game.host, prev, new);
            }
            kept.last = new.uuid(game.host);
        }
    }
    machines::write_back(game, &before, &slots, &mut entity.items[..n]);
}

/// Runs one machine's tick on its block entity and saves its state.
fn tick_block(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let n = kind.slots();
    if entity.items.len() < n {
        entity.items.resize(n, None);
    }
    let mut kept = machine::load::<Kept>(&entity.nbt).unwrap_or_default();
    let clock = game.game_time() as u64;
    match kind {
        Kind::ItemLoad { .. } | Kind::ItemUnload { .. } => {
            tick_items(game, pos, entity, kind, &mut kept)
        }
        Kind::LiquidLoad | Kind::LiquidUnload => {
            tick_liquid(game, pos, entity, kind, &mut kept, clock)
        }
        Kind::EnergyLoad | Kind::EnergyUnload => tick_energy(game, pos, entity, kind, &mut kept),
        Kind::CartDispense => tick_cart_dispenser(game, pos, entity, &mut kept),
        Kind::TrainDispense => tick_train(game, pos, entity, &mut kept, clock),
    }
    machine::store(&mut entity.nbt, &kept);
}

/// The EU side of an energy loader or unloader. A loader takes on every side but its facing one; an
/// unloader takes on none, it only gives.
struct Eu {
    at: BlockSide,
    loads: bool,
}

impl EuTile for Eu {
    fn takes(&self, host: &mut dyn ServerHost) -> bool {
        if !self.loads {
            return false;
        }
        let game = Game::at(host, self.at.level);
        let face = facing(&game, self.at.pos);
        self.at.side.is_some_and(|side| side != face)
    }

    fn demand(&self, host: &mut dyn ServerHost) -> i32 {
        let mut game = Game::at(host, self.at.level);
        game.native_with_mod_block_entity(self.at.pos, |other| {
            let kept = machine::load::<Kept>(&other.nbt).unwrap_or_default();
            (kept.up.capacity() - kept.energy).max(0.0) as i32
        })
        .unwrap_or(0)
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        let mut game = Game::at(host, self.at.level);
        let mut over = false;
        let left = game
            .native_with_mod_block_entity(self.at.pos, |other| {
                let mut kept = machine::load::<Kept>(&other.nbt).unwrap_or_default();
                let (taken, explodes) = loader::receive(&mut kept.energy, packet as f32, &kept.up);
                if explodes {
                    over = true;
                    return packet;
                }
                machine::store(&mut other.nbt, &kept);
                packet - taken as i32
            })
            .unwrap_or(packet);
        if over {
            // The Java `createExplosion` of strength 2 where the loader stands; the packet is refused.
            super::boilers::burst(&mut game, self.at.pos, 2.0);
        }
        left
    }
}

/// A block's part: its placement and its block entity.
#[derive(Clone, Copy)]
struct LoaderBlock(Kind);

#[mod_api::horizon_part]
impl BlockPart for LoaderBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
        if self.0.fixed_side().is_none() {
            owner::face_vertical(host, event);
        }
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if self.0.fixed_side().is_some() {
            return None;
        }
        let states = level.block_states();
        let name = super::ovens::facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", name).ok())
    }

    /// The redstone out: `powered` on every side (the side rule of the original is not wired yet).
    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = powered(level, event.state);
    }

    /// The item and liquid machines show it on the side opposite the cart's; the rest on every side.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if !powered(level, event.state) {
            return;
        }
        let cart = match self.0 {
            Kind::ItemLoad { .. }
            | Kind::ItemUnload { .. }
            | Kind::LiquidLoad
            | Kind::LiquidUnload => self.0.fixed_side().or_else(|| {
                level
                    .state_property(event.state, "facing")
                    .and_then(direction_of)
            }),
            _ => None,
        };
        if cart.is_none_or(|cart| event.face == opposite(cart)) {
            event.signal = 15;
        }
    }
}

/// Whether the block's `powered` state is on.
fn powered(level: &dyn LevelHost, state: BlockState) -> bool {
    level.state_property(state, "powered") == Some("true")
}

#[mod_api::horizon_part]
impl BlockEntityPart for LoaderBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let kind = self.0;
        machines::ticked(host, event, |game, pos, entity| {
            tick_block(game, pos, entity, kind)
        });
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let sheet = screens::sheet(self.0.sheet_block()?)?;
        Some(screens::screen(sheet))
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let Some(sheet) = self.0.sheet_block().and_then(screens::sheet) else {
            return;
        };
        screens::draw(sheet, event);
        let Some(kept) = shown(host, event.pos) else {
            return;
        };
        for (rect, id) in places(self.0) {
            if id >= BUTTONS
                && let Some((item, _)) = content(self.0, &kept, id)
            {
                icon(host, event.draw, event.origin, &item, [rect[0], rect[1]]);
            }
        }
        let data = event.data.to_vec();
        let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
        for (rect, id) in places(self.0) {
            if id >= BUTTONS {
                if let Some((_, count)) = content(self.0, &kept, id)
                    && count > 1
                {
                    page.text(&count.to_string(), [rect[0], rect[1] + 9.0], LABEL);
                }
            } else {
                let (label, on) = button(self.0, &kept, id);
                let colour = if on { LIT } else { DIM };
                page.text(label, [rect[0] + 4.0, rect[1] + 3.0], colour);
            }
        }
        if matches!(self.0, Kind::EnergyLoad | Kind::EnergyUnload) {
            let value = |i: usize| data.get(i).copied().unwrap_or(0);
            page.text(&format!("{} EU", value(0)), [30.0, 55.0], LABEL);
            page.text(&format!("/{}", value(1)), [28.0, 65.0], LABEL);
        }
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let at = event.at;
        places(self.0)
            .into_iter()
            .find(|(rect, _)| inside(*rect, at))
            .map(|(_, id)| {
                if id >= BUTTONS {
                    id + i32::from(event.right)
                } else {
                    id
                }
            })
    }

    /// A click on a filter or a button: the rules change, and the held stack is what the player carries.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.context.pos;
        let held = event.carried.as_ref().map(|stack| game.stack(stack));
        let mut kept = machine::load::<Kept>(&event.entity.nbt).unwrap_or_default();
        press(
            &mut game,
            self.0,
            &mut kept,
            event.context.id,
            held.as_ref(),
        );
        machine::store(&mut event.entity.nbt, &kept);
        game.sync(pos);
    }

    /// What the client needs for the screen: the rules and the filters.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        let kept = machine::load::<Kept>(&event.entity.nbt).unwrap_or_default();
        machine::store(&mut sent, &kept);
        Some(sent)
    }
}

/// The ids a screen click sends: a button is below `BUTTONS`; a phantom filter is `100 + 2 * slot`
/// for an item, `200 + 2 * slot` for a minecart-type or cart filter, `300` for the liquid filter;
/// a right click adds one.
const BUTTONS: i32 = 100;
/// The largest count a phantom slot takes (`PhantomInventory`'s stack limit).
const FILTER_MAX: u32 = 127;
const LIT: u32 = 0x00E0_E0E0;
const DIM: u32 = 0x0077_7777;

/// The buttons and phantom filters of a screen, each with its rectangle and the id it sends.
fn places(kind: Kind) -> Vec<([f32; 4], i32)> {
    let at = |x: f32, y: f32, w: f32, h: f32, id: i32| ([x, y, w, h], id);
    let cart = |x: f32, y: f32, slot: i32| at(x, y, 16.0, 16.0, 200 + 2 * slot);
    match kind {
        Kind::ItemLoad { .. } => {
            let mut list: Vec<_> = (0..9)
                .map(|i| {
                    at(
                        8.0 + 18.0 * (i % 3) as f32,
                        26.0 + 18.0 * (i / 3) as f32,
                        16.0,
                        16.0,
                        100 + 2 * i,
                    )
                })
                .collect();
            list.extend([
                cart(71.0, 26.0, 0),
                cart(89.0, 26.0, 1),
                at(68.0, 62.0, 40.0, 15.0, 0),
                at(66.0, 45.0, 15.0, 15.0, 1),
                at(81.0, 45.0, 15.0, 15.0, 2),
                at(96.0, 45.0, 15.0, 15.0, 3),
            ]);
            list
        }
        Kind::TrainDispense => (0..9)
            .map(|i| cart(8.0 + 18.0 * i as f32, 31.0, i))
            .collect(),
        Kind::LiquidLoad => vec![
            cart(45.0, 21.0, 0),
            cart(63.0, 21.0, 1),
            at(40.0, 45.0, 65.0, 15.0, 0),
            at(40.0, 62.0, 65.0, 15.0, 1),
        ],
        Kind::LiquidUnload => vec![
            at(53.0, 39.0, 16.0, 16.0, 300),
            at(40.0, 60.0, 40.0, 15.0, 0),
        ],
        Kind::EnergyLoad => vec![at(75.0, 18.0, 70.0, 20.0, 0), at(75.0, 42.0, 70.0, 20.0, 1)],
        Kind::EnergyUnload => vec![at(75.0, 18.0, 70.0, 20.0, 0)],
        Kind::ItemUnload { .. } | Kind::CartDispense => Vec::new(),
    }
}

fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    let [x, y, w, h] = rect;
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}

/// The filter a phantom id names, as its item and count.
fn content(kind: Kind, kept: &Kept, id: i32) -> Option<(String, u32)> {
    let (base, slot) = (id / 100, ((id % 100) / 2) as usize);
    match (kind, base) {
        (Kind::ItemLoad { .. }, 1) => kept
            .item_load
            .rules
            .filters
            .get(slot)?
            .clone()
            .map(|filter| (filter.id, filter.count)),
        (Kind::ItemLoad { .. }, 2) => kept
            .item_load
            .rules
            .cart_filters
            .get(slot)?
            .clone()
            .map(|item| (item, 1)),
        (Kind::TrainDispense, 2) => kept.train.pattern.get(slot)?.clone().map(|item| (item, 1)),
        (Kind::LiquidLoad, 2) => kept
            .liquid_load
            .cart_filters
            .get(slot)?
            .clone()
            .map(|item| (item, 1)),
        _ => None,
    }
}

/// A button's label, and whether it is on.
fn button(kind: Kind, kept: &Kept, id: i32) -> (&'static str, bool) {
    let rules = &kept.item_load.rules;
    match (kind, id) {
        (Kind::ItemLoad { .. }, 0) => ("Wait", rules.wait_till_complete),
        (Kind::ItemLoad { .. }, 1) => ("T", matches!(rules.mode, Mode::Transfer)),
        (Kind::ItemLoad { .. }, 2) => ("S", matches!(rules.mode, Mode::Stock)),
        (Kind::ItemLoad { .. }, _) => ("E", matches!(rules.mode, Mode::Excess)),
        (Kind::LiquidLoad, 0) => ("Hold Empty", kept.liquid_load.wait_if_empty),
        (Kind::LiquidLoad, _) => ("Force Full", kept.liquid_load.wait_till_full),
        (Kind::LiquidUnload, _) => ("Empty", kept.liquid_unload.wait_till_empty),
        (Kind::EnergyLoad, 0) => ("Hold Empty", kept.energy_load.wait_if_empty),
        (Kind::EnergyLoad, _) => ("Top Off", kept.energy_load.wait_till_full),
        (Kind::EnergyUnload, _) => ("Wait till Empty", kept.energy_unload.wait_till_empty),
        _ => ("", false),
    }
}

/// The phantom rules of `RailcraftContainer` (`fillPhantomSlot`, `adjustPhantomSlot`): a stack that
/// is not the filter's item fills it (left: its count, right: one); the same item, or no stack,
/// moves the count (left down, right up). A count of 0 clears the filter.
fn press(game: &mut Game, kind: Kind, kept: &mut Kept, id: i32, held: Option<&Stack>) {
    let (base, slot, right) = (id / 100, ((id % 100) / 2) as usize, id % 2 == 1);
    let most = held.map_or(0, |h| machines::stack_size(game, &h.item));
    match (kind, id, base) {
        (Kind::ItemLoad { .. }, 0, _) => flip(&mut kept.item_load.rules.wait_till_complete),
        (Kind::ItemLoad { .. }, 1..=3, _) => {
            kept.item_load.rules.mode = match id {
                1 => Mode::Transfer,
                2 => Mode::Stock,
                _ => Mode::Excess,
            }
        }
        (Kind::ItemLoad { .. }, _, 1) => {
            let filters = &mut kept.item_load.rules.filters;
            filters.resize(9, None);
            if let Some(cell) = filters.get_mut(slot) {
                phantom_item(cell, held, right, most);
            }
        }
        (Kind::ItemLoad { .. }, _, 2) => {
            let cart = &mut kept.item_load.rules.cart_filters;
            cart.resize(2, None);
            if let Some(cell) = cart.get_mut(slot) {
                phantom_cart(cell, held, right);
            }
        }
        (Kind::TrainDispense, _, 2) => {
            let pattern = &mut kept.train.pattern;
            pattern.resize(9, None);
            if let Some(cell) = pattern.get_mut(slot) {
                phantom_cart(cell, held, right);
            }
        }
        (Kind::LiquidLoad, 0, _) => {
            let rules = &mut kept.liquid_load;
            rules.wait_if_empty = !rules.wait_if_empty;
            if !rules.wait_if_empty {
                rules.wait_till_full = false;
            }
        }
        (Kind::LiquidLoad, 1, _) => {
            let rules = &mut kept.liquid_load;
            rules.wait_till_full = !rules.wait_till_full;
            if rules.wait_till_full {
                rules.wait_if_empty = true;
            }
        }
        (Kind::LiquidLoad, _, 2) => {
            let cart = &mut kept.liquid_load.cart_filters;
            cart.resize(2, None);
            if let Some(cell) = cart.get_mut(slot) {
                phantom_cart(cell, held, right);
            }
        }
        (Kind::LiquidUnload, 0, _) => flip(&mut kept.liquid_unload.wait_till_empty),
        (Kind::LiquidUnload, _, 3) => liquid_filter(&mut kept.liquid_unload.filter, held, right),
        (Kind::EnergyLoad, 0, _) => flip(&mut kept.energy_load.wait_if_empty),
        (Kind::EnergyLoad, 1, _) => flip(&mut kept.energy_load.wait_till_full),
        (Kind::EnergyUnload, 0, _) => flip(&mut kept.energy_unload.wait_till_empty),
        _ => {}
    }
}

/// An EU tile that only shows its side to cables (a turbine): it takes nothing and gives nothing from here.
pub(super) struct Source;

impl EuTile for Source {
    fn takes(&self, _: &mut dyn ServerHost) -> bool {
        false
    }

    fn demand(&self, _: &mut dyn ServerHost) -> i32 {
        0
    }

    fn inject(&self, _: &mut dyn ServerHost, packet: i32) -> i32 {
        packet
    }
}

/// The gauge's fluid id (`screens.rs` `fluid`): 1 water, 2 steam, 3 creosote, 4 lava, 0 none.
fn fluid_id(liquid: Option<&str>) -> i32 {
    match liquid {
        Some("minecraft:water") => 1,
        Some("railcraft:steam") => 2,
        Some("railcraft:creosote") => 3,
        Some("minecraft:lava") => 4,
        _ => 0,
    }
}

fn flip(on: &mut bool) {
    *on = !*on;
}

pub(super) fn phantom_item(
    cell: &mut Option<Filter>,
    held: Option<&Stack>,
    right: bool,
    most: u32,
) {
    let same = matches!((held, cell.as_ref()), (Some(h), Some(f)) if f.id == h.item);
    match held {
        Some(h) if !same => {
            *cell = Some(Filter {
                id: h.item.clone(),
                count: if right { 1 } else { h.count.min(FILTER_MAX) },
                most,
            });
        }
        _ => {
            let count = cell.as_ref().map(|f| {
                let next = if right {
                    f.count + 1
                } else {
                    f.count.saturating_sub(1)
                };
                next.min(FILTER_MAX)
            });
            match count {
                Some(0) => *cell = None,
                Some(count) => {
                    if let Some(f) = cell.as_mut() {
                        f.count = count;
                    }
                }
                None => {}
            }
        }
    }
}

/// A minecart filter (`SlotMinecartFilter`): holds one minecart item; an empty hand's left click clears it.
pub(super) fn phantom_cart(cell: &mut Option<String>, held: Option<&Stack>, right: bool) {
    match held {
        Some(h) if cart_kind(&h.item).is_some() => {
            if cell.as_deref() == Some(h.item.as_str()) {
                if !right {
                    *cell = None;
                }
            } else {
                *cell = Some(h.item.clone());
            }
        }
        Some(_) => {}
        None => {
            if !right {
                *cell = None;
            }
        }
    }
}

/// The liquid filter of a liquid unloader: the liquid of the container held; an empty hand's left click clears it.
pub(super) fn liquid_filter(cell: &mut Option<String>, held: Option<&Stack>, right: bool) {
    match held {
        Some(h) => {
            if let Some((liquid, _, _)) = Liquids.emptied(&h.item) {
                *cell = Some(liquid);
            }
        }
        None => {
            if !right {
                *cell = None;
            }
        }
    }
}

/// A stack drawn at a place on the screen, as a slot would show it.
pub(super) fn icon(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    item: &str,
    at: [f32; 2],
) {
    let key = Identifier::parse(item)
        .ok()
        .and_then(|id| host.item_key(&id));
    let stack = Stack {
        item: item.to_string(),
        count: 1,
        damage: 0,
        extra: None,
    };
    if let Some(shown) = key.and_then(|key| game::build(key, &stack)) {
        draw.item_stack(&shown, [origin[0] + at[0], origin[1] + at[1]], 16.0);
    }
}

/// The client's copy of a machine's rules, from the block entity the server sent.
fn shown(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<Kept> {
    let level = host.client_session().client_level()?;
    let nbt = host.block_entity(level, pos?)?.data(host)?;
    Some(machine::load::<Kept>(&nbt).unwrap_or_default())
}

/// The machine's container: its own slots only. The filters are not slots, so no hopper or pipe
/// reaches them; a fixed cart side has no face.
fn container(r: &mut dyn Registrar, name: &str, kind: Kind) {
    let n = kind.slots();
    let all: Vec<usize> = (0..n).collect();
    let (inputs, outputs) = match kind {
        Kind::ItemUnload { .. } => (Vec::new(), all.clone()),
        Kind::LiquidLoad | Kind::LiquidUnload => (vec![0], vec![1]),
        _ => (all.clone(), all.clone()),
    };
    let mut faces: [Vec<usize>; 6] = std::array::from_fn(|_| all.clone());
    if let Some(side) = kind.fixed_side() {
        let index = match side {
            Direction::Down => 0,
            Direction::Up => 1,
            Direction::North => 2,
            Direction::South => 3,
            Direction::West => 4,
            Direction::East => 5,
        };
        faces[index] = Vec::new();
    }
    let block = r.block_key(&id(name));
    r.block_container(
        &block,
        ModContainer {
            slots: n,
            menu: Some(format!("railcraft:slots_{n}").as_str().into()),
            inputs,
            outputs,
            faces,
        },
    );
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in Kind::ALL {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, LoaderBlock(kind)) {
            log::error!("{}: {error:?}", id(name));
        }
        container(r, name, kind);
        if matches!(kind, Kind::EnergyLoad | Kind::EnergyUnload) {
            let loads = matches!(kind, Kind::EnergyLoad);
            r.block_entity_capability(&EU, &entity, move |_, at| Some(Box::new(Eu { at, loads })));
        }
    }
}
