// Blutricity: each machine and wire keeps its conductor (charge, the currents in its links) in its
// block entity. Every tick it runs the domain's link step against the neighbours below, north and
// west of it, then does its own work (generate, store, smelt).

use super::bridge;
use super::world::offset;
use rp2;
use rp2::blutricity::{TileSolarPanel, TileThermopile, TileWindTurbine};
use rp2::{
    BatteryBoxState, BluePowerConductor, BlulectricFurnaceState, Direction, ItemStack, XorShift64,
};

use crate::Entity;
use crate::Game;

/// The wire of the 10 kV line.
const HIGH_WIRE: &str = "rustpower_2:wire_blutricity_insulated";

/// The links' currents, down, north and west.
const LINKS: [&str; 3] = ["link_d", "link_n", "link_w"];

/// The endpoint capacitance of a node's block, spec 2.5.
fn capacitance(block: &str) -> Option<f64> {
    Some(match block.strip_prefix("rustpower_2:")? {
        "solar_panel" => rp2::blutricity::solar::SOLAR_CAPACITANCE,
        "thermopile" => rp2::blutricity::thermopile::THERMOPILE_CAPACITANCE,
        "wire_blutricity" | "wire_jacketed_blutricity" => rp2::BLUE_WIRE_CAPACITANCE,
        "wire_blutricity_insulated" => rp2::HIGH_WIRE_CAPACITANCE,
        "battery_box"
        | "wind_turbine"
        | "blulectric_furnace"
        | "blulectric_alloy_furnace"
        | "transformer"
        | "charging_bench"
        | "blulectric_engine"
        | "pump"
        | "accelerator"
        | "frame_motor"
        | "manager"
        | "retriever"
        | "sorting_machine"
        | "sortron" => 4.0,
        _ => return None,
    })
}

fn number(nbt: &mod_api::Compound, key: &str) -> f64 {
    use mod_api::Tag;
    match nbt.get(&key.into()) {
        Some(Tag::String(s)) => String::from_utf16_lossy(&s.0).parse().unwrap_or(0.0),
        Some(Tag::Int(v)) => f64::from(*v),
        _ => 0.0,
    }
}

pub(super) fn conductor(nbt: &mod_api::Compound, capacitance: f64) -> BluePowerConductor {
    let mut c = BluePowerConductor::new(capacitance);
    c.charge = number(nbt, "charge").max(0.0);
    c.current = number(nbt, "current");
    c.voltage = c.charge / c.capacitance;
    c.links = LINKS.map(|key| number(nbt, key));
    c.passed = number(nbt, "passed");
    c.moving = number(nbt, "moving");
    c.settled = number(nbt, "settled") as u16;
    c
}

pub(super) fn put_conductor(nbt: &mut mod_api::Compound, c: &BluePowerConductor) {
    let [down, north, west] = c.links;
    for (key, value) in [
        ("charge", c.charge),
        ("current", c.current),
        ("voltage", c.voltage),
        ("passed", c.passed),
        ("moving", c.moving),
        ("settled", f64::from(c.settled)),
        (LINKS[0], down),
        (LINKS[1], north),
        (LINKS[2], west),
    ] {
        // The tick only matters while something is on its way: a line at rest is not rewritten.
        if key == "settled" && c.moving.abs() < 5e-5 && c.passed < 5e-5 {
            continue;
        }
        let tag = mod_api::Tag::String(format!("{value:.4}").as_str().into());
        let old = nbt.get(&key.into());
        // What never flowed is not written down.
        if old != Some(&tag) && (old.is_some() || value != 0.0 || key == "voltage") {
            nbt.insert(key.into(), tag);
        }
    }
}

/// The voltage of a machine that is not the one being ticked.
pub(super) fn volts(e: &rp2::ModBlockEntity) -> f64 {
    let charge = e.nbt.get("charge").and_then(|v| v.parse::<f64>().ok());
    charge.unwrap_or(0.0).max(0.0) / 4.0
}

/// Draws `power` from the machine at `pos`, if it has the voltage to work.
pub(super) fn spend(game: &mut Game, pos: [i32; 3], power: f64) {
    game.native_with_mod_block_entity(pos, |e| {
        let mut c = conductor(&e.nbt, 4.0);
        if c.voltage >= 60.0 {
            c.draw_power(power);
            put_conductor(&mut e.nbt, &c);
        }
    });
}

/// Which side of the power a block takes through its face `d`: true for the 10 kV one, that of
/// its own wire. A transformer has the 100 V side in front and the other behind.
fn side(game: &Game, pos: [i32; 3], block: &str, d: Direction) -> Option<bool> {
    if block == HIGH_WIRE {
        return Some(true);
    }
    if block != "rustpower_2:transformer" {
        return Some(false);
    }
    let front = super::world::facing(game, pos);
    if d == front {
        return Some(false);
    }
    (d == super::world::opposite(front)).then_some(true)
}

/// The node a voltmeter at `pos` reads, and whether that is at 10 kV.
pub(super) fn metered(game: &Game, pos: [i32; 3]) -> Option<bool> {
    let block = game.native_block(pos);
    capacitance(&block).map(|_| block == HIGH_WIRE)
}

/// Meters the node at `pos` and works the links it runs, as `iterate`: each block those to its
/// neighbours below, north and west.
pub(super) fn exchange(game: &mut Game, pos: [i32; 3], own: &mut BluePowerConductor) {
    let now = game.game_time();
    own.settle(now);
    let block = game.native_block(pos);
    let toward = [Direction::Down, Direction::North, Direction::West];
    for (n, d) in toward.into_iter().enumerate() {
        let next = offset(pos, d);
        let other = game.native_block(next);
        let high = side(game, pos, &block, d);
        let joined = high.is_some() && high == side(game, next, &other, super::world::opposite(d));
        let Some(cap) = capacitance(&other).filter(|_| joined) else {
            own.links[n] = 0.0;
            continue;
        };
        game.native_with_mod_block_entity(next, |e| {
            let mut c = conductor(&e.nbt, cap);
            c.settle(now);
            own.link(n, &mut c, high == Some(true));
            put_conductor(&mut e.nbt, &c);
        });
    }
}

fn sees_sky(game: &Game, pos: [i32; 3]) -> bool {
    game.native_light(offset(pos, Direction::Up)).1 == 15
}

pub fn is_day(game: &Game) -> bool {
    let (rain, thunder) = game.native_weather();
    rp2::logic::is_daytime(game.native_day_time(), rain, thunder)
}

pub fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(cap) = capacitance(entity.id()) else {
        return;
    };
    let id = entity.id().to_string();
    let mut own = conductor(&entity.nbt, cap);
    exchange(game, pos, &mut own);
    match id.strip_prefix("rustpower_2:").unwrap_or_default() {
        "solar_panel" => {
            let mut panel = TileSolarPanel::new();
            panel.cond = own;
            panel.tick(sees_sky(game, pos), is_day(game));
            own = panel.cond;
        }
        "thermopile" => own = thermopile(game, pos, entity, own),
        "wind_turbine" => own = turbine(game, pos, entity, own),
        "battery_box" => own = battery(game, pos, entity, own),
        "blulectric_furnace" => furnace(game, pos, entity, &mut own),
        "blulectric_alloy_furnace" => alloy(game, pos, entity, &mut own),
        "charging_bench" => charge_items(game, entity, &mut own),
        "blulectric_engine" => engine(game, pos, entity, &mut own),
        "pump" => pump(game, pos, entity, &mut own),
        _ => {}
    }
    put_conductor(&mut entity.nbt, &own);
}

fn thermopile(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    own: BluePowerConductor,
) -> BluePowerConductor {
    let mut t = TileThermopile::new();
    t.cond = own;
    t.ticks = number(&entity.nbt, "ticks") as _;
    t.t_hot = number(&entity.nbt, "t_hot") as _;
    t.t_cold = number(&entity.nbt, "t_cold") as _;
    let around: [(String, bool); 6] = std::array::from_fn(|i| {
        let at = offset(pos, Direction::ALL[i]);
        let still = game.native_block_property(at, "level").as_deref() == Some("0");
        (game.native_block(at), still)
    });
    let nether = game.host.dimension() == "minecraft:the_nether";
    let seen: [(&str, bool); 6] = std::array::from_fn(|i| (around[i].0.as_str(), around[i].1));
    if t.will_rescan() {
        let place = pos.iter().fold(game.game_time() as u64, |h, &v| {
            h.wrapping_mul(31).wrapping_add(v as u64)
        });
        let mut rng = XorShift64::new(place);
        let one_in = |n: u32| (rng.next_u64() >> 32).is_multiple_of(u64::from(n));
        for (i, block) in t.weathers(&seen, nether, one_in) {
            super::world::set(game, offset(pos, Direction::ALL[i]), block);
        }
    }
    t.tick(|| TileThermopile::scan(&seen.map(|(block, _)| block), nether));
    for (key, value) in [
        ("ticks", i64::from(t.ticks as i32)),
        ("t_hot", i64::from(t.t_hot)),
        ("t_cold", i64::from(t.t_cold)),
    ] {
        entity
            .nbt
            .insert(key.into(), mod_api::Tag::Int(value as i32));
    }
    t.cond
}

/// Clear blocks, up to 20, from `pos` in one horizontal direction.
fn turbine(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    own: BluePowerConductor,
) -> BluePowerConductor {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let mut t = TileWindTurbine::from_nbt(&e.nbt);
    t.cond = own;
    let front = super::world::facing(game, pos);
    let mut slot = e.items.first().cloned().flatten();
    let air = |by: [i32; 3]| {
        super::world::is_air(&game.native_block(std::array::from_fn(|i| pos[i] + by[i])))
    };
    let blows = || {
        let (rain, thunder) = game.native_weather();
        let sky = game.host.dimension() != "minecraft:the_nether";
        rp2::blutricity::turbine::wind(game.game_time(), pos[1], sky, rain > 0.2, thunder > 0.9)
    };
    t.tick(&mut slot, front, air, blows);
    t.to_nbt(&mut e.nbt);
    if let Some(first) = e.items.first_mut() {
        *first = slot;
    }
    bridge::store(game, &before, &e, entity);
    let speed = if t.blades.is_some() { t.speed } else { 0 };
    super::pipes::spin(game, pos, entity, speed, t.brakes);
    t.cond
}

fn battery(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    own: BluePowerConductor,
) -> BluePowerConductor {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let mut b = BatteryBoxState::new();
    b.conductor = own;
    b.stored_units = e
        .nbt
        .get("stored")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);
    b.battery_slot_0 = e.items.first().cloned().flatten();
    b.battery_slot_1 = e.items.get(1).cloned().flatten();
    b.tick(super::world::powered(game, pos));
    e.nbt.insert("stored".into(), b.stored_units.to_string());
    for (i, s) in [b.battery_slot_0, b.battery_slot_1].into_iter().enumerate() {
        if let Some(slot) = e.items.get_mut(i) {
            *slot = s;
        }
    }
    bridge::store(game, &before, &e, entity);
    b.conductor
}

fn set_lit(game: &mut Game, pos: [i32; 3], on: bool) {
    let shown = game.native_block_property(pos, "lit").as_deref() == Some("true");
    if shown != on {
        game.native_set_block_property(pos, "lit", if on { "true" } else { "false" });
    }
}

fn furnace(game: &mut Game, pos: [i32; 3], entity: &mut Entity, own: &mut BluePowerConductor) {
    if entity.items.len() < 3 {
        return;
    }
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let mut f = BlulectricFurnaceState {
        cook_ticks: e.nbt.get("cook").and_then(|v| v.parse().ok()).unwrap_or(0),
        active: false,
    };
    let result = entity.items[BlulectricFurnaceState::SLOT_INPUT]
        .as_ref()
        .and_then(|s| game.smelt(&game.stack(s)))
        .map(|c| bridge::stack(&c));
    let mut input = e.items[BlulectricFurnaceState::SLOT_INPUT].clone();
    let mut output = e.items[BlulectricFurnaceState::SLOT_OUTPUT].clone();
    let drawn = f.tick(own.voltage, &mut input, &mut output, |_| result.clone());
    if drawn > 0.0 {
        own.draw_power(drawn);
    }
    e.items[BlulectricFurnaceState::SLOT_INPUT] = input;
    e.items[BlulectricFurnaceState::SLOT_OUTPUT] = output;
    e.nbt.insert("cook".into(), f.cook_ticks.to_string());
    set_lit(game, pos, f.active);
    bridge::store(game, &before, &e, entity);
}

/// The alloy recipes, which also know those of `items` that are another mod's metals.
fn library(
    game: &Game,
    items: &[Option<ItemStack>],
) -> std::sync::MutexGuard<'static, rp2::core::foundation::CraftLib> {
    use rp2::core::foundation::{CraftLib, SHARED_METALS, WILDCARD_DAMAGE};
    static LIBRARY: std::sync::LazyLock<std::sync::Mutex<CraftLib>> =
        std::sync::LazyLock::new(|| {
            let mut lib = CraftLib::default();
            lib.register_default_alloy_recipes();
            lib.into()
        });
    let mut lib = LIBRARY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let ours = |id: &str| id.starts_with("minecraft:") || id.starts_with("rustpower_2:");
    for id in items.iter().flatten().map(|stack| &stack.item_id) {
        let Some(key) = Some(id).filter(|id| !ours(id)).and_then(|id| game.key(id)) else {
            continue;
        };
        let tags = game.host.tags();
        for (ore, tag, _) in SHARED_METALS {
            let tag = mod_api::Identifier::parse(tag)
                .ok()
                .and_then(|id| tags.key(&id));
            if tag.and_then(|tag| tags.is_in_tag(key, tag)) == Some(true) {
                lib.ores.register(ore, id, WILDCARD_DAMAGE);
            }
        }
    }
    lib
}

/// The blulectric alloy furnace: nine inputs, one output, 1000 W-t a tick.
fn alloy(game: &mut Game, pos: [i32; 3], entity: &mut Entity, own: &mut BluePowerConductor) {
    if entity.items.len() < 10 {
        return;
    }
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let mut cook: u32 = e.nbt.get("cook").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut grid: Vec<Option<ItemStack>> = e.items[..9].to_vec();
    let result = library(game, &grid)
        .get_alloy_result(&mut grid, 0, 9, false)
        .filter(|r| {
            e.items[9]
                .as_ref()
                .is_none_or(|o| o.item_id == r.item_id && o.count + r.count <= 64)
        });
    let active = own.voltage >= 60.0 && result.is_some();
    if active {
        own.draw_power(1000.0);
        cook += 1;
        if cook >= 100 {
            cook = 0;
            let mut grid: Vec<Option<ItemStack>> = e.items[..9].to_vec();
            if let Some(r) = library(game, &grid).get_alloy_result(&mut grid, 0, 9, true) {
                e.items[..9].clone_from_slice(&grid);
                match &mut e.items[9] {
                    Some(o) => o.count += r.count,
                    slot @ None => *slot = Some(r),
                }
            }
        }
    } else if result.is_none() {
        cook = 0;
    }
    e.nbt.insert("cook".into(), cook.to_string());
    set_lit(game, pos, active);
    bridge::store(game, &before, &e, entity);
}

/// The solid-fuel alloy furnace.
pub fn alloy_furnace(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    use rp2::machine::alloy_furnace::TileAlloyFurnace;
    if entity.items.len() < 11 {
        return;
    }
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let mut t = TileAlloyFurnace::from_parts(&e.items, &e.data, 2);
    t.tick(&library(game, &e.items));
    t.write_items(&mut e.items);
    e.data = t.menu_data();
    set_lit(game, pos, t.active);
    bridge::store(game, &before, &e, entity);
}

/// The charging bench stores up to 3000 units and hands each battery or sonic screwdriver in it
/// up to 25 a tick (`TileChargingBench`).
fn charge_items(game: &mut Game, entity: &mut Entity, own: &mut BluePowerConductor) {
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let mut stored = number(&entity.nbt, "stored") as i32;
    let charge = (own.voltage * 10.0) as i32;
    if charge > 600 && stored < BENCH_STORAGE {
        let n = ((charge - 600) / 40).min(5).min(BENCH_STORAGE - stored);
        own.draw_power(f64::from(n) * 1000.0);
        stored += n;
    }
    for s in e.items.iter_mut().flatten() {
        if stored > 0 && rp2::is_chargeable(&s.item_id) && s.damage > 1 {
            // Damage is discharge: a full item keeps 1.
            let n = i32::from(s.damage - 1).min(stored).min(25);
            s.damage -= n as u16;
            stored -= n;
        }
    }
    e.nbt.insert("stored".into(), stored.to_string());
    bridge::store(game, &before, &e, entity);
}

/// `TileChargingBench.getMaxStorage`.
const BENCH_STORAGE: i32 = 3000;

/// The blulectric engine winds its flywheel while powered by redstone, and each stroke pushes MJ
/// into the machine it faces (`TileBlueEngine.updateEntity`).
fn engine(game: &mut Game, pos: [i32; 3], entity: &mut Entity, own: &mut BluePowerConductor) {
    use rp2::compat::engine::TileBlueEngine;
    let before = bridge::entity(game, entity);
    let mut e = before.clone();
    let mut t = TileBlueEngine::from_nbt(&e.nbt);
    // It drives what its block faces; `Rotation` is the side it stands on.
    t.rotation = super::world::facing(game, pos).opposite();
    t.conductor = own.clone();
    t.flags.powered = super::world::powered(game, pos);
    let target = rekkit_hooks::power::receiver(game, pos, t.output_side());
    let store = target.as_ref().map(|to| to.store(game.host));
    let mut pushed = 0.0;
    t.tick(|_, flywheel| {
        let Some(to) = store else {
            return 0.0;
        };
        let mj = (to.capacity - to.stored).min(to.max_in).min(flywheel);
        if mj > 0.0 && mj >= to.min_in {
            pushed = mj;
        }
        pushed
    });
    if let Some(to) = target.filter(|_| pushed > 0.0) {
        to.receive(game.host, pushed);
    }
    *own = t.conductor.clone();
    for (k, v) in t.to_nbt() {
        if !matches!(k.as_str(), "charge" | "current" | "voltage") {
            e.nbt.insert(k, v);
        }
    }
    bridge::store(game, &before, &e, entity);
    let stroke = t.flags.active.then_some((t.pump_tick, t.pump_speed));
    super::pipes::engine(game, pos, entity, t.flags.charged, stroke);
}

/// The pump: while powered, each stroke moves what is at its intake to its outlet.
fn pump(game: &mut Game, pos: [i32; 3], entity: &mut Entity, own: &mut BluePowerConductor) {
    use rp2::fluid::pump::TilePump;
    let mut t = TilePump::new(0);
    t.cond = own.clone();
    t.pump_tick = number(&entity.nbt, "stroke") as u8;
    t.active = number(&entity.nbt, "pumping") > 0.0;
    t.charged = t.cond.voltage >= 60.0;
    t.powered = super::world::powered(game, pos);
    super::liquids::into_pump(game, pos, entity, &mut t);
    t.tick();
    super::liquids::out_of_pump(entity, &t);
    let stroke = t.active.then_some(t.pump_tick);
    super::pipes::pump(game, pos, entity, t.charged, stroke);
    *own = t.cond.clone();
    for (key, value) in [
        ("stroke", i32::from(t.pump_tick)),
        ("pumping", i32::from(t.active)),
    ] {
        let tag = mod_api::Tag::Int(value);
        if entity.nbt.get(&key.into()) != Some(&tag) {
            entity.nbt.insert(key.into(), tag);
        }
    }
}
