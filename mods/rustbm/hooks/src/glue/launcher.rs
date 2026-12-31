use std::sync::{Mutex, OnceLock};

<<<<<<< HEAD
=======
use rustbm::explosive::Facing;
use rustbm::launcher::{self, Cruise, CruiseStatus, Panel, Status, Sync, Tier};
use rustbm::missile::{self, Item, Pad, Payload};
use rustbm::protection::Carrier;
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Game, Stack};
use rustbm::explosive::Facing;
use rustbm::launcher::{self, Cruise, CruiseStatus, Panel, Status, Sync, Tier};
use rustbm::missile::{self, Item, Pad, Payload};
use rustbm::protection::Carrier;

use super::field::{self, Field};
use super::machine;
use super::protection;

mod peripheral;

const PLATFORMS: [&str; 3] = [
    "launcher_platform_t1",
    "launcher_platform_t2",
    "launcher_platform_t3",
];
const FRAMES: [&str; 3] = [
    "launcher_support_frame_t1",
    "launcher_support_frame_t2",
    "launcher_support_frame_t3",
];
const PANELS: [&str; 3] = [
    "launcher_control_panel_t1",
    "launcher_control_panel_t2",
    "launcher_control_panel_t3",
];
const TIERS: [Tier; 3] = [Tier::One, Tier::Two, Tier::Three];
const CRUISE: &str = "cruise_launcher";
const FILLER: &str = "rustbm:multiblock_filler";
const NAMESPACE: &str = "rustbm:";
const FACINGS: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const COORDINATOR: &str = "missile_coordinator";
const SIZE: [f32; 2] = [176.0, 166.0];
const PLATFORM_GUI: &str = "rustbm:gui/gui_launcher_platform";
const CRUISE_GUI: &str = "rustbm:gui/gui_cruise_launcher";

const MISSILE: &str = "missile";
const FLIGHT: &str = "flight";
const BUILT: &str = "built";
const LINK: &str = "platform";
const TARGET: &str = "target";
const LOCK: &str = "lock";
const SIGNAL: &str = "signal";

const CELLS: &str = "cells";

const FREQUENCY: &str = "frequency";

const CALLED: &str = "called";
const STATUS: &str = "status";
const ACCURACY: &str = "accuracy";
const PANEL_GUI: &str = "rustbm:gui/launcher_control_panel";
const GREEN: u32 = 0x00_AA00;

const STATUSES: [Status; 8] = [
    Status::Disabled,
    Status::NotConnected,
    Status::Power,
    Status::Empty,
    Status::Invalid,
    Status::TooClose,
    Status::TooFar,
    Status::Ready,
];

static FIELDS: [Field; 5] = [
    Field {
        rect: [110.0, 37.0, 45.0, 12.0],
        digits: 6,
        minus: true,
        range: [-99_999, 999_999],
    },
    Field {
        rect: [110.0, 52.0, 45.0, 12.0],
        digits: 6,
        minus: true,
        range: [-99_999, 999_999],
    },
    Field {
        rect: [110.0, 67.0, 45.0, 12.0],
        digits: 2,
        minus: false,
        range: [0, 99],
    },
    Field {
        rect: [110.0, 82.0, 45.0, 12.0],
        digits: 2,
        minus: false,
        range: [3, 99],
    },
    Field {
        rect: [110.0, 97.0, 45.0, 12.0],
        digits: 4,
        minus: false,
        range: [0, 9_999],
    },
];

type Aim = (String, [i32; 3], [f64; 3]);
static AIMS: Mutex<Vec<Aim>> = Mutex::new(Vec::new());

static MISSILES: OnceLock<Vec<(ItemKey, Item)>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = MISSILES.set(super::missile::keys(r));
    for name in PLATFORMS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, PlatformBlock) {
            log::error!("rustbm:{name}: {error:?}");
        }
        machine::container(r, name, 1, 1, Some(name));
    }
    for (name, tier) in PANELS.into_iter().zip(TIERS) {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, Control(tier)) {
            log::error!("rustbm:{name}: {error:?}");
        }
        machine::joins(r, &entity, tier.store().max_joules);
        peripheral::register(r, &entity);
        machine::screen_only(r, name);
    }
    let entity = r.block_entity_type(CRUISE).blocks(&[CRUISE]).build();
    if let Err(error) = r.block_entity_part(&entity, CruiseBlock) {
        log::error!("rustbm:{CRUISE}: {error:?}");
    }
    machine::joins(r, &entity, launcher::CRUISE_JOULES);
    peripheral::register(r, &entity);
    machine::container(r, CRUISE, 2, 1, Some(CRUISE));
    for name in FRAMES {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, Frame) {
            log::error!("rustbm:{name}: {error:?}");
        }
    }
    let block = r.block_key(&format!("{NAMESPACE}{COORDINATOR}"));
    r.block_part(block, Oriented);
    for name in PLATFORMS {
        r.menu_part(&format!("{NAMESPACE}{name}"), Load(|_| true));
    }
    r.menu_part(&format!("{NAMESPACE}{CRUISE}"), Load(launcher::cruise_fits));
}

pub(super) fn pad_at(game: &Game, at: [i32; 3]) -> Pad {
    let id = game.native_block(at);
    if tier_in(&PLATFORMS, &id).is_some() {
        Pad::Platform
    } else if id == format!("{NAMESPACE}{CRUISE}") {
        Pad::Cruise(aim_of(game.level.dimension_id(), at).unwrap_or(centre(at)))
    } else if id.ends_with("air") {
        Pad::Gone
    } else {
        Pad::Wait
    }
}

fn aim_of(dimension: &str, at: [i32; 3]) -> Option<[f64; 3]> {
    let all = AIMS.lock().ok()?;
    all.iter()
        .find(|(d, p, _)| d == dimension && *p == at)
        .map(|(_, _, target)| *target)
}

fn set_aim(dimension: &str, at: [i32; 3], target: [f64; 3]) {
    if let Ok(mut all) = AIMS.lock() {
        all.retain(|(d, p, _)| d != dimension || *p != at);
        all.push((dimension.to_string(), at, target));
    }
}

fn tier_in(names: &[&str; 3], id: &str) -> Option<Tier> {
    let name = id.strip_prefix(NAMESPACE)?;
    let index = names.iter().position(|n| *n == name)?;
    Tier::from_index(u8::try_from(index).ok()?)
}

fn platform_tier(game: &Game, base: [i32; 3]) -> Option<Tier> {
    tier_in(&PLATFORMS, &game.native_block(base))
}

fn sides(pos: [i32; 3]) -> [[i32; 3]; 4] {
    let [x, y, z] = pos;
    [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(f64::from)
}

fn frame_at(game: &Game, base: [i32; 3]) -> Option<Tier> {
    sides(base)
        .into_iter()
        .find_map(|n| tier_in(&FRAMES, &game.native_block(n)))
}

fn facing_of(game: &Game, pos: [i32; 3]) -> Option<Facing> {
    let label = game.native_block_property(pos, "facing")?;
    Facing::ALL
        .into_iter()
        .find(|facing| FACINGS[usize::from(facing.index())] == label)
}

fn random(game: &mut Game) -> f64 {
    const STEPS: u32 = 1 << 24;
    let bound = i32::try_from(STEPS).unwrap_or(i32::MAX);
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(bound));
    let roll = roll.and_then(Result::ok).map_or(0, i32::unsigned_abs);
    f64::from(roll) / f64::from(STEPS)
}

fn snapshot(game: &mut Game, pos: [i32; 3]) -> Option<Compound> {
    game.native_with_mod_block_entity(pos, |entity| entity.nbt.clone())
}

fn edit(game: &mut Game, pos: [i32; 3], change: impl FnOnce(&mut Compound)) {
    game.native_with_mod_block_entity(pos, |entity| change(&mut entity.nbt));
}

fn item_of(stack: &Stack) -> Option<Item> {
    super::missile::item_of(&stack.item)
}

fn slot0(game: &Game, pos: [i32; 3]) -> Option<Stack> {
    game.item_slot(pos, 0).map(|s| game.stack(&s))
}

fn set0(game: &mut Game, pos: [i32; 3], stack: Option<&Stack>) -> bool {
    let new = match stack {
        Some(stack) => match game.engine(stack) {
            Some(engine) => Some(engine),
            None => return false,
        },
        None => None,
    };
    game.set_item_slot(pos, 0, new)
}

fn missile_of(nbt: &Compound) -> Option<u32> {
    match nbt.get(&MISSILE.into()) {
        Some(Tag::Int(id)) => u32::try_from(*id).ok(),
        _ => None,
    }
}

fn flight_of(nbt: &Compound) -> Option<u8> {
    missile_of(nbt)?;
    u8::try_from(machine::int(nbt, FLIGHT)).ok()
}

fn set_missile(nbt: &mut Compound, missile: Option<(u32, u8)>) {
    let (id, flight) = match missile {
        Some((id, flight)) => (i32::try_from(id).unwrap_or(-1), i32::from(flight)),
        None => (-1, -1),
    };
    machine::set_int(nbt, MISSILE, id);
    machine::set_int(nbt, FLIGHT, flight);
}

fn target_of(nbt: &Compound, default: [f64; 3]) -> [f64; 3] {
    match nbt.get(&TARGET.into()) {
        Some(Tag::IntArray(v)) if v.len() == 3 => [v[0], v[1], v[2]].map(f64::from),
        _ => default,
    }
}

pub(super) fn aim(game: &mut Game, pos: [i32; 3], at: [i32; 3]) -> bool {
    let id = game.native_block(pos);
    let cruise = id == format!("{NAMESPACE}{CRUISE}");
    if !cruise && tier_in(&PANELS, &id).is_none() {
        return false;
    }
    let Some(nbt) = snapshot(game, pos) else {
        return false;
    };
    let y = if cruise {
        at[1]
    } else {
        target_int(&nbt, pos)[1]
    };
    edit(game, pos, |n| {
        n.insert(TARGET.into(), Tag::IntArray(vec![at[0], y, at[2]]));
    });
    true
}

pub(super) fn frequency_of(game: &mut Game, pos: [i32; 3]) -> i32 {
    snapshot(game, pos).map_or(0, |nbt| machine::int(&nbt, FREQUENCY))
}

fn link_of(nbt: &Compound) -> Option<[i32; 3]> {
    match nbt.get(&LINK.into()) {
        Some(Tag::IntArray(values)) if values.len() == 3 => Some([values[0], values[1], values[2]]),
        _ => None,
    }
}

fn set_link(nbt: &mut Compound, base: Option<[i32; 3]>) {
    let values = base.map_or_else(Vec::new, |[x, y, z]| vec![x, y, z]);
    nbt.insert(LINK.into(), Tag::IntArray(values));
}

fn rising(game: &mut Game, pos: [i32; 3], nbt: &Compound) -> bool {
    let powered = game.native_neighbor_signal(pos) > 0;
    let seen = machine::flag(nbt, SIGNAL);
    if powered != seen {
        edit(game, pos, |n| machine::set_flag(n, SIGNAL, powered));
    }
    powered && !seen
}

fn insert(game: &mut Game, pos: [i32; 3], stack: &Stack, accepts: fn(Item) -> bool) -> bool {
    let accepted = item_of(stack).is_some_and(accepts);
    if !accepted || slot0(game, pos).is_some() {
        return false;
    }
    let mut one = stack.clone();
    one.count = 1;
    if !set0(game, pos, Some(&one)) {
        return false;
    }
    game.consume_held();
    true
}

fn room_for(event: &CanPlaceItemEvent<'_>, accepts: fn(Item) -> bool) -> bool {
    let item = event.stack.item();
    let known = MISSILES
        .get()
        .and_then(|all| all.iter().find(|(key, _)| *key == item));
    let missile = known.map(|(_, item)| *item);
    let empty = event.entity.items.first().is_none_or(Option::is_none);
    event.slot == 0 && empty && missile.is_some_and(accepts)
}

fn open(host: &mut dyn ServerHost, pos: [i32; 3], player: u128) -> Option<InteractionResult> {
    let player = host.player(player)?;
    let mut game = Game::new(host)?;
    game.open_menu(pos, player)
        .then_some(InteractionResult::Success)
}

fn short(joules: f64) -> String {
    if joules >= 1e6 {
        format!("{:.1} MJ", joules / 1e6)
    } else if joules >= 1e3 {
        format!("{:.1} kJ", joules / 1e3)
    } else {
        format!("{joules:.1} J")
    }
}

fn shown(tier: Tier) -> usize {
    match tier {
        Tier::One => 2,
        Tier::Two => 4,
        Tier::Three => 5,
    }
}

fn target_int(nbt: &Compound, pos: [i32; 3]) -> [i32; 3] {
    match nbt.get(&TARGET.into()) {
        Some(Tag::IntArray(v)) if v.len() == 3 => [v[0], v[1], v[2]],
        _ => [pos[0], 0, pos[2]],
    }
}

fn current(nbt: &Compound, pos: [i32; 3], index: usize) -> i32 {
    let target = target_int(nbt, pos);
    match index {
        0 => target[0],
        1 => target[2],
        2 => target[1],
        3 => machine::int(nbt, LOCK),
        _ => machine::int(nbt, FREQUENCY),
    }
}

fn set_value(nbt: &mut Compound, pos: [i32; 3], index: usize, value: i32, tier: Tier) {
    match index {
        3 => machine::set_int(nbt, LOCK, value),
        4 => machine::set_int(nbt, FREQUENCY, value),
        _ => {
            let mut target = target_int(nbt, pos);
            let axis = match index {
                0 => 0,
                1 => 2,
                _ => 1,
            };
            target[axis] = if index == 2 && !matches!(tier, Tier::Three) {
                0
            } else {
                value
            };
            nbt.insert(TARGET.into(), Tag::IntArray(target.to_vec()));
        }
    }
}

fn status_of(nbt: &Compound) -> Status {
    usize::try_from(machine::int(nbt, STATUS))
        .ok()
        .and_then(|i| STATUSES.get(i))
        .copied()
        .unwrap_or(Status::Disabled)
}

fn show(game: &mut Game, pos: [i32; 3], nbt: &Compound, status: Status, inaccuracy: i32) {
    let code = STATUSES
        .iter()
        .position(|s| *s == status)
        .and_then(|i| i32::try_from(i).ok())
        .unwrap_or(0);
    if machine::int(nbt, STATUS) == code && machine::int(nbt, ACCURACY) == inaccuracy {
        return;
    }
    edit(game, pos, |n| {
        machine::set_int(n, STATUS, code);
        machine::set_int(n, ACCURACY, inaccuracy);
    });
    game.sync(pos);
}

fn screen_at(places: &[[f32; 2]]) -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: places.iter().copied().map(Some).collect(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        ..Screen::default()
    }
}

fn payload_of(item: Item) -> Option<Payload> {
    let id = match item {
        Item::Missile(id) => id,
        Item::Special(0) => 0,
        Item::Special(meta) => meta + 100,
    };
    Payload::from_id(id)
}

fn banned_missile(game: &Game, pos: [i32; 3], held: Option<Item>) -> bool {
    let Some(payload) = held.and_then(payload_of) else {
        return false;
    };
    let host: &dyn ServerHost = &*game.host;
    let dimension = game.level.dimension_id();
    protection::banned_carrier(host, dimension, pos, Carrier::Missile)
        || matches!(payload, Payload::Kind(kind) if protection::banned_kind(host, dimension, pos, kind))
}

fn sync_missile(
    game: &mut Game,
    pos: [i32; 3],
    nbt: &Compound,
    held: Option<Item>,
    spawn: [f64; 3],
    accepts: fn(Payload) -> bool,
) {
    match launcher::sync(
        held,
        banned_missile(game, pos, held),
        flight_of(nbt),
        spawn,
        pos,
        accepts,
    ) {
        Sync::Keep => {}
        Sync::Spawn(missile) => {
            let flight = missile.payload().id();
            if let Some(id) = super::missile::wait_on_pad(game, *missile) {
                edit(game, pos, |n| set_missile(n, Some((id, flight))));
            }
        }
        Sync::Remove => {
            if let Some(id) = missile_of(nbt) {
                super::missile::remove(game, id);
            }
            edit(game, pos, |n| set_missile(n, None));
        }
    }
}

fn fire_platform(game: &mut Game, base: [i32; 3], target: [f64; 3], lock: i32) {
    let Some(Some(id)) = game.native_with_mod_block_entity(base, |entity| missile_of(&entity.nbt))
    else {
        return;
    };
    let inaccuracy = launcher::inaccuracy(frame_at(game, base));
    let r1 = random(game);
    let r2 = random(game);
    let aim = launcher::aim_spread(target, inaccuracy, r1, r2);
    edit(game, base, |n| set_missile(n, None));
    set0(game, base, None);
    super::missile::launch(game, id, aim, f64::from(lock));
}

fn set_cells(nbt: &mut Compound, cells: &[[i32; 3]]) {
    let flat: Vec<i32> = cells.iter().flatten().copied().collect();
    nbt.insert(CELLS.into(), Tag::IntArray(flat));
}

fn platform_cells(game: &Game, pos: [i32; 3]) -> Option<Vec<[i32; 3]>> {
    let facing = facing_of(game, pos)?;
    let cells = launcher::platform_cells(pos, facing);
    Some(cells.into_iter().skip(1).collect())
}

fn build(game: &mut Game, pos: [i32; 3], cells: &[[i32; 3]]) -> bool {
    if !cells
        .iter()
        .all(|cell| game.native_block(*cell).ends_with("air"))
    {
        return false;
    }
    let dimension = game.level.dimension_id().to_string();
    for cell in cells {
        game.set_block(*cell, FILLER);
    }
    edit(game, pos, |n| {
        machine::set_flag(n, BUILT, true);
        machine::set_home(n, &dimension);
        set_cells(n, cells);
    });

    game.sync(pos);
    true
}

static DUE: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

fn tick_later(host: &mut dyn ServerHost, pos: [i32; 3]) {
    if let (Some(game), Ok(mut due)) = (Game::new(host), DUE.lock()) {
        due.push((game.level.dimension_id().to_string(), pos));
    }
}

pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let due: Vec<_> = {
        let Ok(mut due) = DUE.lock() else {
            return;
        };
        let dimension = level.dimension_id();
        due.extract_if(.., |(at, _)| at == dimension).collect()
    };
    let mut game = Game::at(host, level);
    let mut machines = Vec::new();
    for (_, pos) in due {
        let id = game.native_block(pos);
        if tier_in(&PLATFORMS, &id).is_some() {
            platform_tick(&mut game, pos);
        } else if tier_in(&PANELS, &id).is_some() {
            machines.push(pos);
            panel_tick(&mut game, pos);
        } else if id.strip_prefix(NAMESPACE) == Some(CRUISE) {
            machines.push(pos);
            cruise_tick(&mut game, pos);
        } else if tier_in(&FRAMES, &id).is_some() {
            build(&mut game, pos, &launcher::frame_cells(pos));
        }
    }
    keep_posts(level.dimension_id(), machines);
}

static POSTS: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

fn keep_posts(dimension: &str, posts: Vec<[i32; 3]>) {
    if let Ok(mut all) = POSTS.lock() {
        all.retain(|(d, _)| d.as_str() != dimension);
        all.extend(posts.into_iter().map(|p| (dimension.to_string(), p)));
    }
}

pub(super) fn in_area(dimension: &str, center: [i32; 3], reach: i32) -> Vec<[i32; 3]> {
    let Ok(all) = POSTS.lock() else {
        return Vec::new();
    };
    all.iter()
        .filter(|(d, p)| {
            d.as_str() == dimension
                && (p[0] - center[0]).abs() <= reach
                && (p[2] - center[2]).abs() <= reach
        })
        .map(|(_, p)| *p)
        .collect()
}

pub(super) fn call(game: &mut Game, pos: [i32; 3]) {
    edit(game, pos, |n| machine::set_flag(n, CALLED, true));
}

pub(super) fn ready(game: &mut Game, pos: [i32; 3]) -> bool {
    let id = game.native_block(pos);
    let Some(nbt) = snapshot(game, pos) else {
        return false;
    };
    if let Some(tier) = tier_in(&PANELS, &id) {
        return panel_of(game, pos, tier, &nbt).1.can_launch();
    }
    if id == format!("{NAMESPACE}{CRUISE}") {
        let held = slot0(game, pos).as_ref().and_then(item_of);
        return cruise_of(pos, &nbt, held).can_launch();
    }
    false
}

fn take_call(game: &mut Game, pos: [i32; 3], nbt: &Compound) -> bool {
    let called = machine::flag(nbt, CALLED);
    if called {
        edit(game, pos, |n| machine::set_flag(n, CALLED, false));
    }
    called
}

fn panel_of(
    game: &mut Game,
    pos: [i32; 3],
    tier: Tier,
    nbt: &Compound,
) -> (Option<[i32; 3]>, Panel) {
    let linked = match link_of(nbt).filter(|base| platform_tier(game, *base).is_some()) {
        Some(base) => platform_tier(game, base).map(|t| (base, t)),
        None => sides(pos)
            .into_iter()
            .find_map(|n| platform_tier(game, n).map(|t| (n, t))),
    };
    let base = linked.map(|(base, _)| base);
    let loaded = base.is_some_and(|base| {
        game.native_with_mod_block_entity(base, |entity| missile_of(&entity.nbt).is_some())
            .unwrap_or(false)
    });
    let panel = Panel {
        tier,
        disabled: machine::disabled(nbt),
        joules: machine::joules(nbt),
        platform: linked,
        loaded,
        target: Some(target_of(nbt, [f64::from(pos[0]), 0.0, f64::from(pos[2])])),
    };
    (base, panel)
}

fn platform_tick(game: &mut Game, pos: [i32; 3]) {
    let Some(nbt) = snapshot(game, pos) else {
        return;
    };
    if !machine::flag(&nbt, BUILT)
        && !platform_cells(game, pos).is_some_and(|cells| build(game, pos, &cells))
    {
        return;
    }
    let held = slot0(game, pos).as_ref().and_then(item_of);
    sync_missile(game, pos, &nbt, held, launcher::platform_spawn(pos), |_| {
        true
    });
}

fn panel_tick(game: &mut Game, pos: [i32; 3]) {
    let Some(tier) = tier_in(&PANELS, &game.native_block(pos)) else {
        return;
    };
    let Some(nbt) = snapshot(game, pos) else {
        return;
    };
    let (base, panel) = panel_of(game, pos, tier, &nbt);
    if base != link_of(&nbt) {
        edit(game, pos, |n| set_link(n, base));
    }
    let target = target_of(&nbt, [f64::from(pos[0]), 0.0, f64::from(pos[2])]);
    let frame = base.and_then(|base| frame_at(game, base));
    show(
        game,
        pos,
        &nbt,
        panel.status(),
        launcher::inaccuracy(frame) as i32,
    );
    let edge = rising(game, pos, &nbt);
    let called = take_call(game, pos, &nbt);
    let fire = (edge || called) && panel.can_launch();
    edit(game, pos, machine::count_down);
    if let (true, Some(base)) = (fire, base) {
        edit(game, pos, |n| machine::set_joules(n, 0.0));
        game.sync(pos);
        let lock = launcher::lock_height(machine::int(&nbt, LOCK));
        fire_platform(game, base, target, lock);
    }
}

fn cruise_of(pos: [i32; 3], nbt: &Compound, held: Option<Item>) -> Cruise {
    Cruise {
        at: pos,
        disabled: machine::disabled(nbt),
        joules: machine::joules(nbt),
        flight: missile_of(nbt).is_some(),
        slot: held,
        target: Some(target_of(nbt, centre(pos))),
    }
}

fn drain_battery(game: &mut Game, pos: [i32; 3]) {
    let Some(nbt) = snapshot(game, pos) else {
        return;
    };
    let have = machine::joules(&nbt);
    if machine::disabled(&nbt) || have >= launcher::CRUISE_JOULES {
        return;
    }
    let room = ((launcher::CRUISE_JOULES - have) / machine::JOULES_PER_EU).floor() as i32;
    let place = ItemPlace::BlockEntity {
        level: game.level,
        pos,
        side: None,
        slot: 1,
    };
    let Some(battery) = place.capability(&mut *game.host, &rekkit_hooks::eu::EU_ITEM) else {
        return;
    };

    let given = battery.discharge(&mut *game.host, room, i32::MAX, false);
    if given > 0 {
        let kept = (have + f64::from(given) * machine::JOULES_PER_EU).min(launcher::CRUISE_JOULES);
        edit(game, pos, |n| machine::set_joules(n, kept));

        if game.game_time().rem_euclid(10) == 0 {
            game.sync(pos);
        }
    }
}

fn cruise_tick(game: &mut Game, pos: [i32; 3]) {
    drain_battery(game, pos);
    let Some(nbt) = snapshot(game, pos) else {
        return;
    };
    let held = slot0(game, pos).as_ref().and_then(item_of);
    sync_missile(
        game,
        pos,
        &nbt,
        held,
        launcher::cruise_spawn(pos),
        launcher::cruise_payload,
    );
    let Some(nbt) = snapshot(game, pos) else {
        return;
    };
    if machine::home(&nbt).is_none() {
        let dimension = game.level.dimension_id().to_string();
        edit(game, pos, |n| machine::set_home(n, &dimension));
    }
    let target = target_of(&nbt, centre(pos));
    set_aim(game.level.dimension_id(), pos, target);
    let cruise = cruise_of(pos, &nbt, held);
    let edge = rising(game, pos, &nbt);
    let called = take_call(game, pos, &nbt);
    let fire = (edge || called) && cruise.can_launch();
    edit(game, pos, machine::count_down);
    if let (true, Some(id)) = (fire, missile_of(&nbt)) {
        edit(game, pos, |n| {
            machine::set_joules(n, 0.0);
            set_missile(n, None);
        });
        set0(game, pos, None);
        game.sync(pos);
        super::missile::launch(game, id, target, missile::CLIMB);
    }
}

pub(super) fn claim(game: &mut Game, cell: [i32; 3], id: u32) {
    let flight = match slot0(game, cell).as_ref().and_then(item_of) {
        Some(Item::Missile(meta)) => meta,
        Some(Item::Special(0)) | None => 0,
        Some(Item::Special(meta)) => meta + 100,
    };
    edit(game, cell, |n| set_missile(n, Some((id, flight))));
}

fn let_go(event: &PreRemoveSideEffectsEvent<'_>) {
    let nbt = &event.entity.nbt;
    let Some(Tag::IntArray(flat)) = nbt.get(&CELLS.into()) else {
        return;
    };
    let cells = flat.as_chunks::<3>().0.to_vec();
    machine::clear_built(nbt, cells);
}

fn placed_facing(yaw: f32) -> &'static str {
    const ORDER: [&str; 4] = ["south", "west", "north", "east"];
    let index = (f64::from(yaw) * 4.0 / 360.0 + 0.5).floor() as i64 & 3;
    ORDER[index as usize]
}

pub(super) fn refuse(
    level: &dyn LevelHost,
    [x, y, z]: [i32; 3],
    cells: &[[i32; 3]],
    grounded: bool,
) -> Option<Option<BlockState>> {
    let free = cells.iter().all(|&cell| {
        level
            .block_state(cell)
            .and_then(|state| level.state_block(state))
            .is_none_or(|id| id.ends_with("air"))
    });
    let stands = !grounded
        || level.face_sturdy([x, y - 1, z], BlockFace::Up, SupportType::Full) != Some(false);
    (!(free && stands)).then_some(None)
}

fn set_facing(host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
    let Some(player) = event.placer.and_then(|placer| placer.uuid(host)) else {
        return;
    };
    let pos = event.pos;
    let mut game = Game::at(host, event.level).with_player(player, None);
    let Some([yaw, _]) = game.look() else {
        return;
    };
    game.native_set_block_property(pos, "facing", placed_facing(yaw));
}

struct Oriented;

#[mod_api::horizon_part]
impl BlockPart for Oriented {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        refuse(level, [x, y, z], &[], true)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        set_facing(host, event);
    }
}

struct Frame;

#[mod_api::horizon_part]
impl BlockPart for Frame {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        refuse(level, [x, y, z], &launcher::frame_cells([x, y, z]), true)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        set_facing(host, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Frame {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if !machine::flag(&event.entity.nbt, BUILT) {
            tick_later(host, event.pos);
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let_go(event);
    }
}

struct Load(fn(Item) -> bool);

#[mod_api::horizon_part]
impl MenuPart for Load {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let id = event.stack.item().id(host).to_string();
        let missile = super::missile::item_of(&id);
        let battery = event.slot == 1 && rekkit_hooks::eu::EU_ITEM.covers(host, event.stack.item());
        event.may_place &= (event.slot == 0 && missile.is_some_and(self.0)) || battery;
        event.max_stack = 1;
    }
}

struct PlatformBlock;

#[mod_api::horizon_part]
impl BlockPart for PlatformBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        let facing = match placed_facing(event.context.yaw) {
            "north" | "south" => Facing::North,
            _ => Facing::East,
        };
        let cells = launcher::platform_cells([x, y, z], facing);
        refuse(level, [x, y, z], &cells[1..], false)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        set_facing(host, event);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let stack = game.held()?.clone();
        insert(&mut game, pos, &stack, |_| true).then_some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open(host, event.click.pos, event.click.player)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PlatformBlock {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(room_for(event, |_| true))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick_later(host, event.pos);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen_at(&[[84.0, 47.0]]))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(event.draw, event.origin, PLATFORM_GUI, SIZE);
        page.text("Launcher Platform", [48.0, 6.0], LABEL);
        page.text("Place Missile", [63.0, 28.0], LABEL);
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let_go(event);
    }
}

struct Control(Tier);

#[mod_api::horizon_part]
impl BlockPart for Control {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        refuse(level, [x, y, z], &[], true)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open(host, event.click.pos, event.click.player)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        set_facing(host, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Control {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],

            slots: vec![machine::HIDDEN],
            inventory_x: -9999.0,
            inventory_y: -9999.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        field::click(host, &FIELDS[..shown(self.0)], event.at);
        None
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some((index, c)) = field::split(event.context.id) else {
            return;
        };
        let pos = event.context.pos;
        let Some(field) = FIELDS[..shown(self.0)].get(index) else {
            return;
        };
        let value = field::edit(current(&event.entity.nbt, pos, index), field, c);
        set_value(&mut event.entity.nbt, pos, index, value, self.0);
        if let Some(mut game) = Game::new(host) {
            game.sync(pos);
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let nbt = machine::behind(host, event.pos).unwrap_or_default();
        let pos = event.pos.unwrap_or_default();
        let shown = shown(self.0);
        let mut page = Page::new(event.draw, event.origin, PANEL_GUI, SIZE);
        page.text("Launcher Control Panel", [30.0, 6.0], LABEL);
        page.text("Missile Target", [12.0, 25.0], LABEL);
        page.text("X-Coord:", [25.0, 40.0], LABEL);
        page.text("Z-Coord:", [25.0, 55.0], LABEL);
        for (index, field) in FIELDS[..shown].iter().enumerate() {
            field::draw(&mut page, host, index, field, current(&nbt, pos, index));
        }
        if shown > 2 {
            page.text("Detonation Height:", [12.0, 68.0], LABEL);
            page.text("Lock Height:", [12.0, 83.0], LABEL);
        }
        if shown > 4 {
            page.text("Frequency:", [12.0, 98.0], LABEL);
        }
        let inaccuracy = machine::int(&nbt, ACCURACY);
        page.text(
            &format!("Inaccuracy: {inaccuracy} blocks"),
            [12.0, 113.0],
            LABEL,
        );
        let status = status_of(&nbt);
        let colour = if matches!(status, Status::Ready) {
            GREEN
        } else {
            LABEL
        };
        page.text(&format!("Status: {}", status.text()), [12.0, 125.0], colour);
        let store = self.0.store();
        page.text(&format!("Voltage: {}v", store.volts), [12.0, 137.0], LABEL);
        let energy = format!(
            "{}/{}",
            short(machine::joules(&nbt)),
            short(store.max_joules)
        );
        page.text(&energy, [12.0, 150.0], LABEL);
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick_later(host, event.pos);
    }
}

fn cruise_target(nbt: &Compound, pos: [i32; 3]) -> [i32; 3] {
    match nbt.get(&TARGET.into()) {
        Some(Tag::IntArray(v)) if v.len() == 3 => [v[0], v[1], v[2]],
        _ => pos,
    }
}

fn cruise_value(nbt: &Compound, pos: [i32; 3], index: usize) -> i32 {
    if index < 3 {
        cruise_target(nbt, pos)[index]
    } else {
        machine::int(nbt, FREQUENCY)
    }
}

fn cruise_set(nbt: &mut Compound, pos: [i32; 3], index: usize, value: i32) {
    if index < 3 {
        let mut target = cruise_target(nbt, pos);
        target[index] = value;
        nbt.insert(TARGET.into(), Tag::IntArray(target.to_vec()));
    } else {
        machine::set_int(nbt, FREQUENCY, value);
    }
}

struct CruiseBlock;

#[mod_api::horizon_part]
impl BlockPart for CruiseBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        refuse(level, [x, y, z], &[], true)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        set_facing(host, event);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let stack = game.held()?.clone();
        insert(&mut game, pos, &stack, launcher::cruise_fits).then_some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open(host, event.click.pos, event.click.player)
    }
}

static CRUISE_FIELDS: [Field; 4] = [
    Field {
        rect: [20.0, 21.0, 35.0, 12.0],
        digits: 6,
        minus: true,
        range: [-99_999, 999_999],
    },
    Field {
        rect: [20.0, 37.0, 35.0, 12.0],
        digits: 6,
        minus: true,
        range: [-99_999, 999_999],
    },
    Field {
        rect: [20.0, 52.0, 35.0, 12.0],
        digits: 6,
        minus: true,
        range: [-99_999, 999_999],
    },
    Field {
        rect: [70.0, 33.0, 35.0, 12.0],
        digits: 4,
        minus: false,
        range: [0, 9999],
    },
];

#[mod_api::horizon_part]
impl BlockEntityPart for CruiseBlock {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(room_for(event, launcher::cruise_fits))
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen_at(&[[151.0, 23.0], [151.0, 47.0]]))
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        field::click(host, &CRUISE_FIELDS, event.at);
        None
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some((index, c)) = field::split(event.context.id) else {
            return;
        };
        let Some(field) = CRUISE_FIELDS.get(index) else {
            return;
        };
        let pos = event.context.pos;
        let typed = field::edit(cruise_value(&event.entity.nbt, pos, index), field, c);
        cruise_set(
            &mut event.entity.nbt,
            pos,
            index,
            field::clamp(field, typed),
        );
        if let Some(mut game) = Game::new(host) {
            game.sync(event.context.pos);
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(event.draw, event.origin, CRUISE_GUI, SIZE);
        page.text("Cruise Launcher", [52.0, 6.0], LABEL);
        page.text("Frequency:", [70.0, 20.0], LABEL);
        for (i, label) in ["X:", "Y:", "Z:"].into_iter().enumerate() {
            page.text(label, [8.0, [23.0, 39.0, 54.0][i]], LABEL);
        }
        let nbt = machine::behind(host, event.pos).unwrap_or_default();
        let pos = event.pos.unwrap_or_default();
        for (index, field) in CRUISE_FIELDS.iter().enumerate() {
            field::draw(
                &mut page,
                host,
                index,
                field,
                cruise_value(&nbt, pos, index),
            );
        }
        let status = cruise_of(pos, &nbt, None).status();
        let colour = if matches!(status, CruiseStatus::Ready) {
            GREEN
        } else {
            LABEL
        };
        page.text(status.text(), [70.0, 50.0], colour);
        page.text(&format!("{:?}v", machine::VOLTAGE), [70.0, 60.0], LABEL);
        let energy = format!(
            "{}/{}",
            machine::display(machine::joules(&nbt), machine::JOULE, true),
            machine::display(launcher::CRUISE_JOULES, machine::JOULE, true)
        );
        page.text(&energy, [70.0, 70.0], LABEL);
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if let (Some(home), Ok(mut all)) = (machine::home(&event.entity.nbt), AIMS.lock()) {
            all.retain(|(d, p, _)| *d != home || *p != pos);
        }
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick_later(host, event.pos);
    }
}
