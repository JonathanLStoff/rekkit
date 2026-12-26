//! Capacitors, wrenches, igniter, chiller and multimeter. A tool's RF is kept in its own custom data
//! ("energy"); a capacitor's on/off state is "active".

use std::collections::HashMap;

use mod_api::*;
use rekkit_hooks::rf::RF;
use rekkit_hooks::{Game, bridge};
use thermal::tool;

const NS: &str = "thermal_expansion:";
const ENERGY: &str = "energy";
const ACTIVE: &str = "active";
/// The four facings a wrench turns a block through, in order.
const TURNS: [&str; 4] = ["north", "east", "south", "west"];
const SIX_TURNS: [&str; 6] = ["north", "east", "south", "west", "up", "down"];
const CAPACITORS: [&str; 6] = [
    "capacitor_creative",
    "capacitor_potato",
    "capacitor_basic",
    "capacitor_hardened",
    "capacitor_reinforced",
    "capacitor_resonant",
];

fn stored(stack: &ItemStack) -> u64 {
    bridge::custom_data(stack)
        .get(ENERGY)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

fn set_entry(stack: &mut ItemStack, key: &str, value: String) {
    let entries = HashMap::from([(key.to_string(), value)]);
    bridge::set_custom_data(stack, &entries, None);
}

/// The player's main hand holds `stack` with `edit` applied.
fn edit_held(
    host: &mut dyn ServerHost,
    player: u128,
    stack: &ItemStack,
    edit: impl FnOnce(&mut ItemStack),
) -> Option<()> {
    let mut next = stack.clone();
    edit(&mut next);
    let mut game = Game::new(host)?.with_player(player, Some(&next));
    let held = game.stack(&next);
    game.set_held(&held);
    Some(())
}

/// Whether the item in hand can pay `cost` (creative pays nothing).
fn can_pay(game: &Game, stack: &ItemStack, cost: u64) -> bool {
    game.is_creative() || stored(stack) >= cost
}

/// Takes `cost` RF from the item in hand, once a change is made. Creative takes none.
fn pay(host: &mut dyn ServerHost, player: u128, stack: &ItemStack, cost: u64) -> Option<()> {
    let creative = Game::new(host)?
        .with_player(player, Some(stack))
        .is_creative();
    if creative {
        return Some(());
    }
    let left = stored(stack).saturating_sub(cost);
    edit_held(host, player, stack, |s| {
        set_entry(s, ENERGY, left.to_string())
    })
}

/// A capacitor: sneak + use in the air turns it on or off. Charging held items is not done yet
/// (the item hooks have no player for `inventory_tick`).
struct CapacitorItem;

#[mod_api::horizon_part]
impl ItemPart for CapacitorItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || !game.is_sneaking() {
            return None;
        }
        let feet = game.feet()?;
        let active = bridge::custom_data(event.stack)
            .get(ACTIVE)
            .is_some_and(|v| v == "1");
        let pitch = if active { 0.5 } else { 0.8 };
        game.play_sound("random.orb", feet, 0.2, pitch);
        let flag = if active { "0" } else { "1" };
        edit_held(host, event.player, event.stack, |s| {
            set_entry(s, ACTIVE, flag.into())
        })?;
        Some(InteractionResult::Success)
    }
}

/// The wrench and the battle wrench: sneak takes a block of this mod down, a plain use turns its
/// facing. A block without a facing is not touched.
struct Wrench;

/// Takes the block down. Its block-entity slots and installed augments come out of the engine's
/// own removal (`set_block` runs the side effects), so only the block's loot is dropped here.
fn dismantle(game: &mut Game, pos: [i32; 3]) -> bool {
    let drops = game.block_drops(pos);
    if !game.set_block(pos, "minecraft:air") {
        return false;
    }
    for drop in drops {
        game.pop_resource(pos, drop);
    }
    true
}

/// The block's facing, one step on. Dynamos turn through six faces, the other blocks four.
fn turn(game: &mut Game, pos: [i32; 3]) -> bool {
    let six = game.native_block(pos).contains("dynamo_");
    let order: &[&str] = if six { &SIX_TURNS } else { &TURNS };
    let Some(now) = game.native_block_property(pos, "facing") else {
        return false;
    };
    let Some(at) = order.iter().position(|&f| f == now) else {
        return false;
    };
    game.native_set_block_property(pos, "facing", order[(at + 1) % order.len()])
}

#[mod_api::horizon_part]
impl ItemPart for Wrench {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if !game.native_block(event.pos).starts_with(NS) {
            return None;
        }
        let done = if game.is_sneaking() {
            dismantle(&mut game, event.pos)
        } else {
            turn(&mut game, event.pos)
        };
        if !done {
            return None;
        }
        game.answer()
    }
}

/// The block a sneaking click in the air reaches (`ItemIgniter`/`ItemChiller` reach ray) and the
/// face it enters through. shortcut: a 0.1-block march along the look ray, no engine ray cast.
fn reach(game: &Game, range: f64) -> Option<([i32; 3], [i32; 3])> {
    let [eye, look] = game.sight()?;
    let mut last = None;
    let mut t = 0.0;
    while t <= range {
        let at = [0, 1, 2].map(|i| (eye[i] + look[i] * t).floor() as i32);
        if game.native_block(at) != "minecraft:air" {
            let prev = last.unwrap_or(at);
            let face = [0, 1, 2].map(|i| prev[i] - at[i]);
            return Some((at, face));
        }
        last = Some(at);
        t += 0.1;
    }
    None
}

/// The igniter's change: fire on the air next to the block. TNT is not lit (no priming hook).
fn ignite(game: &mut Game, pos: [i32; 3], face: [i32; 3]) -> bool {
    if game.native_block(pos) == "minecraft:tnt" {
        return false;
    }
    let at = [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]];
    game.native_block(at) == "minecraft:air" && game.set_block(at, "minecraft:fire")
}

/// The chiller's change: water source to ice, lava source to obsidian, else snow on the open side.
/// shortcut: snow is placed on any non-air block below it, with no can-survive check.
fn chill(game: &mut Game, pos: [i32; 3], face: [i32; 3]) -> bool {
    let block = game.native_block(pos);
    let source = game.native_block_property(pos, "level").as_deref() == Some("0");
    match block.as_str() {
        "minecraft:water" if source => game.set_block(pos, "minecraft:ice"),
        "minecraft:lava" if source => game.set_block(pos, "minecraft:obsidian"),
        "minecraft:snow" => false,
        _ => {
            let at = [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]];
            block != "minecraft:air"
                && game.native_block(at) == "minecraft:air"
                && game.set_block_with(at, "minecraft:snow", &[("layers", "1")])
        }
    }
}

/// Runs an energy tool's change on `pos`/`face` and pays for it: a block click (`use_on`) or,
/// sneaking in the air, the block the look ray reaches (`use_item`).
fn energy_use(
    host: &mut dyn ServerHost,
    player: u128,
    stack: &ItemStack,
    hand: Hand,
    (cost, range): (u64, f64),
    change: fn(&mut Game, [i32; 3], [i32; 3]) -> bool,
    target: Option<([i32; 3], [i32; 3])>,
) -> Option<InteractionResult> {
    if hand != Hand::Main {
        return None;
    }
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    if !can_pay(&game, stack, cost) {
        return None;
    }
    let (pos, face) = match target {
        Some(hit) => hit,
        None => reach(&game, range)?,
    };
    if !change(&mut game, pos, face) {
        return None;
    }
    game.answer()?;
    pay(host, player, stack, cost)?;
    Some(InteractionResult::Success)
}

/// The igniter: a block next to the clicked one catches fire, and the change costs RF.
struct Igniter;

#[mod_api::horizon_part]
impl ItemPart for Igniter {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let target = Some((event.pos, event.face));
        energy_use(
            host,
            event.player,
            event.stack,
            event.hand,
            (tool::IGNITER_ENERGY, tool::IGNITER_RANGE),
            ignite,
            target,
        )
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || !game.is_sneaking() {
            return None;
        }
        energy_use(
            host,
            event.player,
            event.stack,
            event.hand,
            (tool::IGNITER_ENERGY, tool::IGNITER_RANGE),
            ignite,
            None,
        )
    }
}

/// The chiller: see `chill`. Each change costs RF.
struct Chiller;

#[mod_api::horizon_part]
impl ItemPart for Chiller {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let target = Some((event.pos, event.face));
        energy_use(
            host,
            event.player,
            event.stack,
            event.hand,
            (tool::CHILLER_ENERGY, tool::CHILLER_RANGE),
            chill,
            target,
        )
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || !game.is_sneaking() {
            return None;
        }
        energy_use(
            host,
            event.player,
            event.stack,
            event.hand,
            (tool::CHILLER_ENERGY, tool::CHILLER_RANGE),
            chill,
            None,
        )
    }
}

/// The multimeter: a block of this mod reads out its id and, where it holds RF, its store.
struct Multimeter;

#[mod_api::horizon_part]
impl ItemPart for Multimeter {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let pos = event.pos;
        if !game.native_block(pos).starts_with(NS) {
            return None;
        }
        let line = game.native_block(pos);
        game.native_chat(&line);
        if let Some(cap) = game.level.capability(game.host, &RF, pos, None) {
            let store = cap.store(game.host);
            let line = format!("{} / {} RF", store.stored, store.capacity);
            game.native_chat(&line);
        }
        game.answer()
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in CAPACITORS {
        if tool::capacitor(name).is_some() {
            let key = r.item_key(&format!("{NS}{name}"));
            r.item_part(key, CapacitorItem);
        }
    }
    for name in ["wrench", "battle_wrench"] {
        let key = r.item_key(&format!("{NS}{name}"));
        r.item_part(key, Wrench);
    }
    let key = r.item_key(&format!("{NS}igniter"));
    r.item_part(key, Igniter);
    let key = r.item_key(&format!("{NS}chiller"));
    r.item_part(key, Chiller);
    let key = r.item_key(&format!("{NS}multimeter"));
    r.item_part(key, Multimeter);
}
