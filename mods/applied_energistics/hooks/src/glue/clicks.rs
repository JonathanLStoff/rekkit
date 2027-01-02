//! What a right click does: on the blocks, and with the items of the mod.

use super::blocks::turn;
use super::devices::{self, own};
use super::layout::PRIORITY;
use super::stores::read_cell;
use super::windows::{self, Opening};
use super::{grind, id, item_of, name_of, net, set_property, stack_of};
use ae::network::{Pos, beside};
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::sync::{Mutex, PoisonError};

const NO_GRID: &str = "Unable to communicate with controller.";
/// How far the electric tools reach.
const REACH: f64 = 5.0;
/// Seconds a creature burns that the vibration catalyst hits.
const BURNS: i32 = 8;
/// What a cell comes apart into, with the housing.
const PARTS: [(&str, &str); 4] = [
    ("storage_cell_1k", "storage_cell"),
    ("storage_cell_4k", "storage_segment"),
    ("storage_cell_16k", "storage_block"),
    ("storage_cell_64k", "storage_cluster"),
];

pub fn register(r: &mut dyn Registrar) {
    let cells = PARTS.map(|(cell, _)| cell);
    let others = [
        "quartz_wrench",
        "conversion_matrix",
        "wireless_access_terminal",
        "encoded_pattern",
        "entropy_accelerator",
        "vibration_catalyst",
        "quartz_cutting_knife",
    ];
    for name in cells.into_iter().chain(others) {
        let item = r.item_key(&id(name));
        r.item_part(item, Tool);
    }
}

fn is_wrench(item: &str) -> bool {
    item.ends_with("wrench")
}

/// A click on one of our blocks; false when it does nothing.
pub fn block(host: &mut dyn ServerHost, player: u128, pos: Pos, held: Option<&ItemStack>) -> bool {
    let Some(game) = Game::new(host) else {
        return false;
    };
    let mut game = game.with_player(player, held);
    let id = game.native_block(pos);
    let Some(name) = name_of(&id) else {
        return false;
    };
    let item = held.map(|s| game.item_id(s.item())).unwrap_or_default();
    let (sneaks, wrench) = (game.is_sneaking(), is_wrench(&item));
    if name == "storage_monitor" {
        monitor(&mut game, pos, held, sneaks, wrench);
        return true;
    }
    if wrench && sneaks {
        if !matches!(name, "drive" | "chest" | "storage_bus") {
            return false;
        }
        windows::open(host, player, Opening::new(PRIORITY, pos));
        return true;
    }
    if wrench && turn(&mut game, pos) {
        return true;
    }
    if sneaks {
        return false;
    }
    if name == "quartz_grindstone" && item == super::id("wooden_crank") {
        if grind::set_crank(&mut game, pos) {
            game.consume_held();
        }
        return true;
    }
    let complete = game.native_block_property(pos, "complete").as_deref() == Some("true");
    let mut at = pos;
    let menu = match name {
        "crank_top" => {
            grind::turn(&mut game, pos);
            return true;
        }
        "pattern_provider" if !complete => "patterns",
        "pattern_provider" | "containment_wall" | "heat_vent" => {
            let provider = net::with(&mut game, pos, |_, net| net.provider_of(pos));
            let Some(provider) = provider.flatten() else {
                return false;
            };
            at = provider;
            "chamber"
        }
        "access_terminal" | "crafting_terminal" | "crafting_monitor" => {
            if !net::is_on(&game, pos) {
                let known = net::with(&mut game, pos, |_, _| ()).is_some();
                let dark = name == "crafting_monitor" && known;
                game.native_chat(if dark {
                    "Crafting Monitor has no power."
                } else {
                    NO_GRID
                });
                return true;
            }
            match name {
                "access_terminal" => "terminal",
                "crafting_terminal" => "crafting_terminal",
                _ => "monitor",
            }
        }
        "controller" => "controller",
        "drive" => "drive",
        "chest" => "chest",
        "pattern_encoder" => "encoder",
        "wireless_access_point" => "wireless",
        "interface" => "interface",
        "preformatter" => "preformatter",
        "import_bus" | "export_bus" => "bus",
        "level_emitter" => "emitter",
        "storage_bus" => "storage_bus",
        "io_port" => "io_port",
        "quartz_grindstone" => "grinder",
        _ => return false,
    };
    windows::open(host, player, Opening::new(menu, at));
    true
}

/// `BlockStorageMonitor#onBlockActivated`.
fn monitor(game: &mut Game, pos: Pos, held: Option<&ItemStack>, sneaks: bool, wrench: bool) {
    let item = held.map(|s| stack_of(&game.stack(s)).item);
    let matrix = item
        .as_ref()
        .is_some_and(|i| *i == own("conversion_matrix"));
    if sneaks && matrix {
        if set_property(game, pos, "upgraded", "true") {
            game.consume_held();
        }
        return;
    }
    let locked = devices::device(game, pos).locked;
    if sneaks && wrench {
        devices::set(game, pos, |d| d.locked = !locked);
        game.native_chat(if locked {
            "Storage Monitor is now unlocked."
        } else {
            "Storage Monitor is now locked."
        });
        return;
    }
    if !net::is_on(game, pos) {
        let known = net::with(game, pos, |_, _| ()).is_some();
        game.native_chat(if known {
            "Storage Monitor has no power."
        } else {
            NO_GRID
        });
        return;
    }
    if !locked {
        devices::set(game, pos, |d| {
            d.ghosts = vec![item.map(|item| item.many(1))];
            d.shown = 0;
        });
        return;
    }
    let upgraded = game.native_block_property(pos, "upgraded").as_deref() == Some("true");
    let shown = devices::device(game, pos).filter().into_iter().next();
    if let Some(shown) = shown.filter(|_| upgraded) {
        let got = net::with(game, pos, |game, net| {
            net.storage(game, |access| access.extract(&shown, 64))
        });
        if let Some(got @ 1..) = got {
            let front = super::side_at(game, pos).unwrap_or(2);
            game.pop_resource(beside(pos, front), item_of(&shown, got));
        }
    }
}

struct Tool;

/// The block the catalyst heated last, and when: the client sends the same click a second time as
/// a use in the air, which would boil away the water the ice just became.
static HEATED: Mutex<Option<(Pos, i64)>> = Mutex::new(None);

#[mod_api::horizon_part]
impl ItemPart for Tool {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let held = event.stack.clone();
        let mut game = Game::new(host)?.with_player(event.player, Some(&held));
        let item = game.item_id(held.item());
        let done = match name_of(&item)? {
            "quartz_wrench" | "conversion_matrix" => {
                block(host, event.player, event.pos, Some(&held))
            }
            "entropy_accelerator" => cool(&mut game, event.pos),
            "vibration_catalyst" => {
                let done = heat(&mut game, event.pos);
                let now = game.game_time();
                *HEATED.lock().unwrap_or_else(PoisonError::into_inner) =
                    done.then_some((event.pos, now));
                done
            }
            _ => false,
        };
        done.then_some(InteractionResult::Success)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let held = event.stack.clone();
        let mut game = Game::new(host)?.with_player(event.player, Some(&held));
        let item = game.item_id(held.item());
        let name = name_of(&item)?;
        let done = match name {
            "wireless_access_terminal" => {
                let what = linked(&mut game, &held);
                match what {
                    Some(what) => windows::open(host, event.player, what),
                    None => game.native_chat("Wireless Access Terminal - No Signal"),
                }
                true
            }
            "encoded_pattern" if game.is_sneaking() => {
                game.set_held(&item_of(&own("blank_pattern"), i64::from(held.count())));
                true
            }
            "entropy_accelerator" | "vibration_catalyst" => {
                let heated = *HEATED.lock().unwrap_or_else(PoisonError::into_inner);
                let now = game.game_time();
                let fresh = |pos| heated.is_some_and(|(at, when)| at == pos && now - when < 3);
                let fluid = seen_fluid(&game).filter(|pos| !fresh(*pos));
                fluid.is_some_and(|pos| match name {
                    "entropy_accelerator" => cool(&mut game, pos),
                    _ => heat(&mut game, pos),
                })
            }
            _ if game.is_sneaking() => {
                let part = PARTS.iter().find(|(cell, _)| *cell == name);
                let blank = read_cell(&item, &held).is_some_and(|cell| cell.stacks.is_empty());
                let part = part.filter(|_| blank);
                part.is_some_and(|(_, part)| {
                    let fits = game.give_whole(&item_of(&own(part), 1));
                    if fits {
                        game.set_held(&item_of(&own("storage_cell_housing"), 1));
                    }
                    fits
                })
            }
            _ => false,
        };
        done.then_some(InteractionResult::Success)
    }

    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let catalyst = host
            .acting_player()
            .and_then(|p| host.living(p.entity()))
            .and_then(|living| living.equipment(&*host, EquipmentSlot::MainHand))
            .is_some_and(|held| held.item().id(&*host) == id("vibration_catalyst"));
        if catalyst && let Some(target) = host.entity(event.entity) {
            let _ = target.set_remaining_fire_ticks(host, BURNS * 20);
        }
    }

    /// The knife stays in the grid, a little blunter.
    fn crafting_remainder(&self, host: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        if event.stack.item().id(host) != id("quartz_cutting_knife") {
            return;
        }
        let most = host.max_damage(event.stack.item()).unwrap_or(0);
        let damage = event.stack.damage() + 1;
        *event.remainder = (damage < most).then(|| {
            let mut knife = event.stack.clone();
            knife.set_damage(damage);
            knife
        });
    }
}

/// The controller a wireless terminal is linked to, if it is in reach and has not changed.
fn linked(game: &mut Game, held: &ItemStack) -> Option<Opening> {
    let data = bridge::custom_data(held);
    let mut at = data.get("at")?.split(' ').map(str::parse);
    let mut next = || at.next()?.ok();
    let at: Pos = [next()?, next()?, next()?];
    let same = data.get("level")? == game.level.dimension_id();
    if !same || windows::key(game, at).to_string() != *data.get("key")? {
        return None;
    }
    let from = game.feet()?;
    let reaches = net::with(game, at, |game, net| net.on && net.reaches(game, from));
    (reaches == Some(true)).then(|| Opening {
        remote: true,
        ..Opening::new("terminal", at)
    })
}

/// The first fluid the player looks at.
fn seen_fluid(game: &Game) -> Option<Pos> {
    let [eye, look] = game.sight()?;
    let steps = (1..=(REACH * 10.0) as i32).map(|i| f64::from(i) / 10.0);
    let mut blocks = steps.map(|far| [0, 1, 2].map(|i| (eye[i] + look[i] * far).floor() as i32));
    let pos = blocks.find(|pos| game.native_block(*pos) != "minecraft:air")?;
    let block = game.native_block(pos);
    matches!(block.as_str(), "minecraft:water" | "minecraft:lava").then_some(pos)
}

fn hiss(game: &mut Game, pos: Pos) {
    let at = pos.map(|v| f64::from(v) + 0.5);
    game.play_sound("minecraft:item.flintandsteel.use", at, 1.0, 1.0);
}

fn is_source(game: &Game, pos: Pos) -> bool {
    game.native_block_property(pos, "level").as_deref() == Some("0")
}

/// `toolEntropyAccelerator`: what it makes of a block.
// shortcut: both electric tools work without a charge, as the original's do without IndustrialCraft.
fn cool(game: &mut Game, pos: Pos) -> bool {
    let block = game.native_block(pos);
    let (new, drop) = match block.as_str() {
        "minecraft:stone" => ("minecraft:cobblestone", None),
        "minecraft:stone_bricks" => ("minecraft:cracked_stone_bricks", None),
        "minecraft:lava" => ("minecraft:obsidian", None),
        "minecraft:water" if is_source(game, pos) => ("minecraft:ice", None),
        "minecraft:water" => ("minecraft:air", Some("minecraft:snowball")),
        _ => return false,
    };
    game.set_block(pos, new);
    if let Some(drop) = drop {
        game.pop_resource(pos, item_of(&ae::item::Item::plain(drop), 1));
    }
    hiss(game, pos);
    true
}

/// `toolVibrationCatalyst`: ice melts, water boils away, and what a furnace would smelt is smelted.
fn heat(game: &mut Game, pos: Pos) -> bool {
    let block = game.native_block(pos);
    let new = match block.as_str() {
        "minecraft:ice" => Some("minecraft:water"),
        "minecraft:water" => Some("minecraft:air"),
        _ => None,
    };
    if let Some(new) = new {
        game.set_block(pos, new);
        hiss(game, pos);
        return true;
    }
    let drops = game.block_drops(pos);
    let mut smelted = false;
    let mut out: Vec<Stack> = Vec::new();
    for drop in drops {
        let made = game.smelt(&drop);
        smelted |= made.is_some();
        out.push(made.map_or(drop.clone(), |made| Stack {
            count: made.count * drop.count,
            ..made
        }));
    }
    if !smelted {
        return false;
    }
    // One block of what came out takes its place; the rest falls.
    let place = out.iter().position(|s| game.is_block(&s.item));
    let block = place.map_or("minecraft:air".to_string(), |i| out[i].item.clone());
    if let Some(i) = place {
        out[i].count -= 1;
    }
    game.set_block(pos, &block);
    for stack in out.into_iter().filter(|s| s.count > 0) {
        game.pop_resource(pos, stack);
    }
    hiss(game, pos);
    true
}
