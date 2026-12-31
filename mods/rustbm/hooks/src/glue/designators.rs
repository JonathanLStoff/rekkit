<<<<<<< HEAD
=======
use rustbm::explosive::Kind;
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::Game;
use rustbm::explosive::Kind;

use super::explosive::prime;
use super::handheld::{charge_item, custom_data};
use super::launcher;
use super::machine;

const GUN: &str = "rustbm:radar_gun";
const DESIGNATOR: &str = "rustbm:laser_designator";
const DETONATOR: &str = "rustbm:remote_detonator";
const MACHINES: [&str; 5] = [
    "rustbm:launcher_platform",
    "rustbm:launcher_support_frame",
    "rustbm:radar_station",
    "rustbm:emp_tower",
    "rustbm:missile_coordinator",
];
const CUSTOM_DATA: &str = "minecraft:custom_data";

const GUN_JOULES: f64 = 80_000.0;
const SCAN_JOULES: f64 = 1_000.0;
const DESIGNATOR_JOULES: f64 = 60_000.0;
const STRIKE_JOULES: f64 = 5_000.0;
const DETONATOR_JOULES: f64 = 50_000.0;
const DETONATE_JOULES: f64 = 1_500.0;

const SCAN_REACH: f64 = 1_000.0;
const LOCK_REACH: f64 = 5.0;
const DETONATE_REACH: f64 = 100.0;
const AIR_REACH: f64 = 400.0;

const STRIKE_RANGE: i32 = 200;

const COUNTDOWN: i32 = 119;

pub fn register(r: &mut dyn Registrar) {
    let gun = r.item_key(GUN);
    r.item_part(gun, Gun);
    charge_item(r, GUN, GUN_JOULES);
    let designator = r.item_key(DESIGNATOR);
    r.item_part(designator, Designator);
    charge_item(r, DESIGNATOR, DESIGNATOR_JOULES);
    let detonator = r.item_key(DETONATOR);
    r.item_part(detonator, Detonator);
    charge_item(r, DETONATOR, DETONATOR_JOULES);
}

fn edit_data(stack: &mut ItemStack, change: impl FnOnce(&mut Compound)) {
    let mut data = custom_data(stack);
    change(&mut data);
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("the item's data was not kept: {error:?}");
    }
}

fn saved(data: &Compound) -> [i32; 3] {
    ["x", "y", "z"].map(|key| machine::int(data, key))
}

fn set_strike(data: &mut Compound, countdown: i32, count: i32, delay: i32) {
    data.insert("launcherCountDown".into(), Tag::Int(countdown));
    data.insert("launcherCount".into(), Tag::Int(count));
    data.insert("launcherDelay".into(), Tag::Int(delay));
}

fn looked_at(game: &Game, reach: f64) -> Option<[i32; 3]> {
    let [eye, view] = game.sight()?;
    let to = [0, 1, 2].map(|a| eye[a] + view[a] * reach);
    let host: &dyn ServerHost = &*game.host;
    let hit = game
        .level
        .clip(host, eye, to, ClipBlock::Collider, ClipFluid::None)?;
    (!hit.miss).then_some(hit.block)
}

fn grey(event: &mut TooltipEvent<'_>, line: &str) {
    event.lines.push((Text::literal(line), 0xFFAA_AAAA));
}

pub(super) fn frequency_line(event: &mut TooltipEvent<'_>) {
    let line = match machine::int(&custom_data(event.stack), "frequency") {
        0 => "Frequency: Not Set".to_string(),
        n => format!("Frequency: {n}"),
    };
    grey(event, &line);
}

fn is_launcher(id: &str) -> bool {
    id.starts_with("rustbm:launcher_control_panel") || id == "rustbm:cruise_launcher"
}

fn fires(game: &Game, pos: [i32; 3]) -> bool {
    let id = game.native_block(pos);
    [Kind::Condensed, Kind::Breaching]
        .into_iter()
        .any(|kind| id == format!("rustbm:{}", kind.block()))
}

fn first_click(
    host: &mut dyn ServerHost,
    event: &OnItemUseFirstEvent<'_>,
    act: fn(&mut dyn ServerHost, &ItemStack, [i32; 3], u128) -> Option<InteractionResult>,
) -> Option<InteractionResult> {
    act(host, event.stack, event.click.pos, event.click.player)
}

struct Gun;

#[mod_api::horizon_part]
impl ItemPart for Gun {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let [x, y, z] = saved(&custom_data(event.stack));
        grey(event, "Saved Coordinates:");
        grey(event, &format!("X: {x}, Y: {y}, Z: {z}"));
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        scan(host, event)
    }

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        first_click(host, event, aim)
    }
}

fn scan(host: &mut dyn ServerHost, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let hit = looked_at(&game, SCAN_REACH)?;
    if is_launcher(&game.native_block(hit)) {
        return None;
    }
    if machine::joules(&custom_data(event.stack)) <= SCAN_JOULES {
        game.native_chat("Radar gun out of electricity!");
        return Some(InteractionResult::Success);
    }
    let mut gun = event.stack.clone();
    edit_data(&mut gun, |data| {
        for (key, value) in ["x", "y", "z"].into_iter().zip(hit) {
            data.insert(key.into(), Tag::Int(value));
        }
        machine::set_joules(data, machine::joules(data) - SCAN_JOULES);
    });
    let held = game.stack(&gun);
    game.set_held(&held);
    let [x, y, z] = hit;
    game.native_chat(&format!("Scanned Coordinates: X:{x}, Y:{y}, Z:{z}"));
    Some(InteractionResult::Success)
}

fn aim(
    host: &mut dyn ServerHost,
    stack: &ItemStack,
    pos: [i32; 3],
    player: u128,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    if !is_launcher(&game.native_block(pos)) {
        return None;
    }
    let at = saved(&custom_data(stack));
    if at == [0, 0, 0] {
        game.native_chat("You must scan a coordinate!");
        return Some(InteractionResult::Success);
    }
    if !launcher::aim(&mut game, pos, at) {
        return None;
    }
    game.native_chat("Coordinate information transfered!");
    Some(InteractionResult::Success)
}

struct Designator;

#[mod_api::horizon_part]
impl ItemPart for Designator {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        frequency_line(event);
    }

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        first_click(host, event, tune)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        call(host, event)
    }
}

fn tune(
    host: &mut dyn ServerHost,
    stack: &ItemStack,
    pos: [i32; 3],
    player: u128,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    if !is_launcher(&game.native_block(pos)) {
        return None;
    }
    let frequency = launcher::frequency_of(&mut game, pos);
    if frequency <= 0 {
        game.native_chat("Frequency must be greater than zero.");
        return None;
    }
    let mut designator = stack.clone();
    edit_data(&mut designator, |data| {
        data.insert("frequency".into(), Tag::Int(frequency));
    });
    let held = game.stack(&designator);
    game.set_held(&held);
    game.native_chat(&format!("Laser designator frequency Set: {frequency}"));
    None
}

fn call(host: &mut dyn ServerHost, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let data = custom_data(event.stack);
    if machine::int(&data, "launcherCountDown") > 0 {
        return None;
    }
    let hit = looked_at(&game, AIR_REACH)?;
    let id = game.native_block(hit);
    if is_launcher(&id) || MACHINES.iter().any(|machine| id.starts_with(machine)) {
        return None;
    }
    if machine::joules(&data) <= STRIKE_JOULES {
        game.native_chat("Laser designator out of electricity!");
        return Some(InteractionResult::Success);
    }
    let frequency = machine::int(&data, "frequency");
    if frequency <= 0 {
        game.native_chat("Laser designator frequency not set!");
        return Some(InteractionResult::Success);
    }
    for pos in linked(&mut game, frequency) {
        launcher::aim(&mut game, pos, hit);
    }
    if ready(&mut game, frequency).is_empty() {
        return None;
    }
    let mut designator = event.stack.clone();
    edit_data(&mut designator, |data| {
        machine::set_joules(data, machine::joules(data) - STRIKE_JOULES);
        set_strike(data, COUNTDOWN, 0, 0);
    });
    let held = game.stack(&designator);
    game.set_held(&held);
    game.native_chat("Calling air strike into designated position!");
    Some(InteractionResult::Success)
}

fn linked(game: &mut Game, frequency: i32) -> Vec<[i32; 3]> {
    let Some(feet) = game.feet() else {
        return Vec::new();
    };
    let dimension = game.level.dimension_id().to_string();
    let mut found = launcher::in_area(&dimension, feet.map(|c| c.floor() as i32), STRIKE_RANGE);
    found.retain(|pos| launcher::frequency_of(game, *pos) == frequency);
    found
}

fn ready(game: &mut Game, frequency: i32) -> Vec<[i32; 3]> {
    let mut found = linked(game, frequency);
    found.retain(|pos| launcher::ready(game, *pos));
    found
}

pub fn player_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    for (slot, stack) in player.inventory_slots(&*host).unwrap_or_default() {
        if &*stack.item().id(&*host) != DESIGNATOR {
            continue;
        }
        let data = custom_data(&stack);
        let strike = ["launcherCountDown", "launcherCount", "launcherDelay"]
            .map(|key| machine::int(&data, key));
        if strike[0] <= 0 && strike[1] <= 0 {
            continue;
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(player.uuid(), Some(&stack));
        let [countdown, count, delay] =
            strike_step(&mut game, machine::int(&data, "frequency"), strike);
        let mut kept = stack.clone();
        edit_data(&mut kept, |data| set_strike(data, countdown, count, delay));
        if let Err(error) = player.set_inventory_slot(host, slot, Some(kept)) {
            log::error!("the strike's countdown was not kept: {error:?}");
        }
    }
}

fn strike_step(
    game: &mut Game,
    frequency: i32,
    [mut countdown, mut count, mut delay]: [i32; 3],
) -> [i32; 3] {
    let launchers = ready(game, frequency);
    if launchers.is_empty() {
        return [0; 3];
    }
    if countdown > 0 {
        if countdown % 20 == 0 {
            game.native_chat(&format!("Calling air strike in: {}", countdown / 20));
        }
        if countdown == 1 {
            count = launchers.len() as i32;
            delay = 0;
            game.native_chat("Incoming air strike!");
        }
        countdown -= 1;
    }
    if count > 0 {
        if delay % 40 == 0 {
            if let Some(pos) = launchers.get((count - 1) as usize) {
                launcher::call(game, *pos);
            }
            count -= 1;
        }
        delay = if count == 0 { 0 } else { delay + 1 };
    }
    [countdown, count, delay]
}

struct Detonator;

#[mod_api::horizon_part]
impl ItemPart for Detonator {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let data = custom_data(event.stack);
        if data.contains_key(&"x".into()) {
            let [x, y, z] = saved(&data);
            grey(event, "Linked Explosive:");
            grey(event, &format!("X: {x}, Y: {y}, Z: {z}"));
        } else {
            let line = Text::literal("No Linked Explosive");
            event.lines.push((line, 0xFFAA_0000));
        }
    }

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        first_click(host, event, lock).or_else(|| fire(host, event.stack, event.click.player))
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if just_locked(host, event.stack, event.player) {
            return None;
        }
        fire(host, event.stack, event.player)
    }
}

fn lock(
    host: &mut dyn ServerHost,
    stack: &ItemStack,
    pos: [i32; 3],
    player: u128,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    if !game.is_sneaking() || !fires(&game, pos) {
        return None;
    }
    if machine::joules(&custom_data(stack)) <= DETONATE_JOULES {
        game.native_chat("Remote out of electricity!");
        return Some(InteractionResult::Success);
    }
    let mut remote = stack.clone();
    edit_data(&mut remote, |data| {
        for (key, value) in ["x", "y", "z"].into_iter().zip(pos) {
            data.insert(key.into(), Tag::Int(value));
        }
        machine::set_joules(data, machine::joules(data) - DETONATE_JOULES);
    });
    let held = game.stack(&remote);
    game.set_held(&held);
    let [x, y, z] = pos;
    game.native_chat(&format!("Remote Locked to: X:{x}, Y:{y}, Z:{z}"));
    Some(InteractionResult::Success)
}

fn just_locked(host: &mut dyn ServerHost, stack: &ItemStack, player: u128) -> bool {
    let Some(game) = Game::new(host) else {
        return false;
    };
    let game = game.with_player(player, Some(stack));
    game.is_sneaking() && looked_at(&game, LOCK_REACH) == Some(saved(&custom_data(stack)))
}

fn fire(host: &mut dyn ServerHost, stack: &ItemStack, player: u128) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    let data = custom_data(stack);
    let pos = if game.is_sneaking() {
        saved(&data)
    } else {
        looked_at(&game, DETONATE_REACH)?
    };
    if !fires(&game, pos) {
        return None;
    }
    if machine::joules(&data) <= DETONATE_JOULES {
        game.native_chat("Remote out of electricity!");
        return Some(InteractionResult::Success);
    }
    let level = game.level;
    let mut remote = stack.clone();
    edit_data(&mut remote, |data| {
        machine::set_joules(data, machine::joules(data) - DETONATE_JOULES);
    });
    let held = game.stack(&remote);
    game.set_held(&held);
    prime(host, level, pos, false);
    Some(InteractionResult::Success)
}
