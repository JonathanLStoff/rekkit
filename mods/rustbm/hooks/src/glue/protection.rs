use std::sync::Mutex;

<<<<<<< HEAD
=======
use rustbm::explosive::{Kind, What};
use rustbm::protection::{Carrier, Flags, Protection, Region};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_core::grid::BlockPos;
use rekkit_hooks::Game;
use rustbm::explosive::{Kind, What};
use rustbm::protection::{Carrier, Flags, Protection, Region};

use super::{blast, movers};

const FILE: &str = "protection.json";

const USAGE: &str = "Usage: /rustbm ban|unban <x1> <y1> <z1> <x2> <y2> <z2> <what>";

const WHATS: &str =
    "global, explosive, minecart, missile, grenade, railgun, or an explosive block name";

enum Change {
    Flag(fn(&mut Flags) -> &mut bool),
    Kind(Kind),
}

fn number(dimension: &str) -> Option<i32> {
    match dimension {
        "minecraft:overworld" => Some(0),
        "minecraft:the_nether" => Some(-1),
        "minecraft:the_end" => Some(1),
        _ => None,
    }
}

fn block(pos: [i32; 3]) -> BlockPos {
    BlockPos::new(pos[0], pos[1], pos[2])
}

static CACHE: Mutex<Option<Protection>> = Mutex::new(None);

pub fn forget() {
    if let Ok(mut cache) = CACHE.lock() {
        *cache = None;
    }
}

fn read(host: &dyn ServerHost) -> Result<Protection, String> {
    let path = ConfigPath::new(FILE).map_err(|e| format!("{e:?}"))?;
    match host.world_data_files().read(&path) {
        Ok(bytes) => {
            ::serde_json::from_slice(&bytes).map_err(|e| format!("{FILE} is damaged: {e}"))
        }
        Err(_) => Ok(Protection::default()),
    }
}

fn ask(host: &dyn ServerHost, question: impl Fn(&Protection) -> bool) -> bool {
    if let Ok(cache) = CACHE.lock()
        && let Some(protection) = cache.as_ref()
    {
        return question(protection);
    }
    let protection = read(host).unwrap_or_else(|error| {
        log::error!("rustbm: no region is protected: {error}");
        Protection::default()
    });
    let answer = question(&protection);
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some(protection);
    }
    answer
}

fn save(host: &dyn ServerHost, protection: &Protection) -> Result<(), String> {
    let path = ConfigPath::new(FILE).map_err(|e| format!("{e:?}"))?;
    let bytes = ::serde_json::to_vec(protection).map_err(|e| e.to_string())?;
    host.world_data_files()
        .write(&path, &bytes)
        .map_err(|e| format!("{e:?}"))
}

pub fn banned(host: &dyn ServerHost, dimension: &str, pos: [i32; 3], what: What) -> bool {
    let Some(dimension) = number(dimension) else {
        return false;
    };
    ask(host, |p| p.banned(dimension, block(pos), what))
}

pub fn banned_kind(host: &dyn ServerHost, dimension: &str, pos: [i32; 3], kind: Kind) -> bool {
    let Some(dimension) = number(dimension) else {
        return false;
    };
    ask(host, |p| p.banned_kind(dimension, block(pos), kind))
}

pub fn banned_carrier(
    host: &dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    carrier: Carrier,
) -> bool {
    let Some(dimension) = number(dimension) else {
        return false;
    };
    ask(host, |p| p.banned_carrier(dimension, block(pos), carrier))
}

pub fn banned_spread(host: &dyn ServerHost, dimension: &str, pos: [i32; 3]) -> bool {
    let Some(dimension) = number(dimension) else {
        return false;
    };
    ask(host, |p| p.banned_spread(dimension, block(pos)))
}

pub fn banned_railgun(host: &dyn ServerHost, dimension: &str, pos: [i32; 3]) -> bool {
    let Some(dimension) = number(dimension) else {
        return false;
    };
    ask(host, |p| p.banned_railgun(dimension, block(pos)))
}

pub fn disabled(host: &dyn ServerHost, kind: Kind) -> bool {
    ask(host, |p| p.disabled(kind))
}

pub fn drop_item(game: &mut Game, id: &str, at: [f64; 3], pickup_delay: i16) -> Option<u32> {
    let stack = game.key(id).map(ItemStack::of)?;
    let dimension = game.level.dimension_id();
    let mut item = Compound::default();
    item.insert("id".into(), Tag::String(id.into()));
    item.insert("count".into(), Tag::Int(1));

    let mut nbt = Compound::default();
    nbt.insert("Item".into(), Tag::Compound(item));
    nbt.insert("PickupDelay".into(), Tag::Short(pickup_delay));
    let entity_id = game.host.summon(dimension, "minecraft:item", at, nbt)?;
    let entity = game.host.entity(entity_id)?;
    if let Some(item) = game.host.item_entity(entity) {
        let _ = item.set_stack(game.host, stack);
    }
    Some(entity_id)
}

pub fn register_commands(commands: &mut Vec<Command>) {
    let corners = "<x1:integer> <y1:integer> <z1:integer> <x2:integer> <y2:integer> <z2:integer>";
    commands.push(Command::op(&format!("rustbm ban {corners} <what:word>"), 2));
<<<<<<< HEAD
    commands.push(Command::op(
        &format!("rustbm unban {corners} <what:word>"),
        2,
    ));
=======
    commands.push(Command::op(&format!("rustbm unban {corners} <what:word>"), 2));
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    commands.push(Command::op("rustbm disable <what:word>", 2));
    commands.push(Command::op("rustbm enable <what:word>", 2));
    commands.push(Command::op("rustbm lag <radius:integer>", 2));
}

fn int(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name)? {
        CommandArgumentValue::Integer(value) => Some(*value),
        _ => None,
    }
}

fn word(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name)? {
        CommandArgumentValue::String(value) => Some(value.clone()),
        _ => None,
    }
}

fn kind_of(what: &str) -> Option<Kind> {
    Kind::ALL.into_iter().find(|kind| kind.block() == what)
}

fn change_of(what: &str) -> Option<Change> {
    let flag: fn(&mut Flags) -> &mut bool = match what {
        "global" => |f| &mut f.global,
        "explosive" => |f| &mut f.explosive,
        "minecart" => |f| &mut f.minecart,
        "missile" => |f| &mut f.missile,
        "grenade" => |f| &mut f.grenade,
        "railgun" => |f| &mut f.railgun,
        _ => return Some(Change::Kind(kind_of(what)?)),
    };
    Some(Change::Flag(flag))
}

fn set(protection: &mut Protection, region: Region, change: &Change, on: bool) {
    let index = protection.regions.iter().position(|r| {
        r.dimension == region.dimension && r.min == region.min && r.max == region.max
    });
    let index = match index {
        Some(index) => index,
        None if on => {
            protection.regions.push(Region {
                flags: Flags::default(),
                ..region
            });
            protection.regions.len() - 1
        }
        None => return,
    };
    let flags = &mut protection.regions[index].flags;
    match change {
        Change::Flag(flag) => *flag(flags) = on,
        Change::Kind(kind) => {
            flags.kinds.retain(|k| k != kind);
            if on {
                flags.kinds.push(*kind);
            }
        }
    }
    if protection.regions[index].flags == Flags::default() {
        protection.regions.remove(index);
    }
}

fn set_disabled(protection: &mut Protection, kind: Kind, on: bool) {
    protection.disabled.retain(|k| *k != kind);
    if on {
        protection.disabled.push(kind);
    }
}

const TOGGLE_USAGE: &str = "Usage: /rustbm disable|enable <explosive block name>";

const LAG_USAGE: &str = "Usage: /rustbm lag <radius> (1 to 9999)";

fn lag(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let reply = |host: &mut dyn ServerHost, line: String| {
        let _ = host.commands().feedback(Text::literal(&line));
    };
    let Some(radius) = int(command, "radius").filter(|r| (1..=9999).contains(r)) else {
        reply(host, LAG_USAGE.into());
        return;
    };
    let Some(name) = [
        (DimensionKey::OVERWORLD, "minecraft:overworld"),
        (DimensionKey::NETHER, "minecraft:the_nether"),
        (DimensionKey::END, "minecraft:the_end"),
    ]
    .into_iter()
    .find(|(key, _)| *key == command.dimension)
    .map(|(_, name)| name) else {
        reply(
            host,
            "Lag removal works in the three vanilla dimensions only.".into(),
        );
        return;
    };
    let center = command.position;
    let range = f64::from(radius);
    blast::lag(name, center, range);
    if let Some(level) = host.level(name) {
        movers::settle(host, level, center, range);
    }
    reply(
        host,
        format!("Removed all RustBM lag sources within {radius} radius."),
    );
}

fn reply(host: &mut dyn ServerHost, line: String) {
    let _ = host.commands().feedback(Text::literal(&line));
}

fn edit(host: &mut dyn ServerHost, change: impl FnOnce(&mut Protection) -> String) {
    let mut protection = match read(&*host) {
        Ok(protection) => protection,
        Err(error) => {
            reply(host, format!("Region protection not changed: {error}"));
            return;
        }
    };
    let done = change(&mut protection);
    match save(&*host, &protection) {
        Ok(()) => {
            forget();
            reply(host, done);
        }
        Err(error) => reply(host, format!("Region protection not saved: {error}")),
    }
}

fn toggle(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let on = matches!(command.literals.as_slice(), [_, action] if action == "disable");
    let Some(what) = word(command, "what") else {
        reply(host, TOGGLE_USAGE.into());
        return;
    };
    let Some(kind) = kind_of(&what) else {
        reply(
            host,
            format!("Unknown explosive \"{what}\". Use an explosive block name."),
        );
        return;
    };
    let state = if on { "disabled" } else { "enabled" };
    edit(host, |protection| {
        set_disabled(protection, kind, on);
        format!("Explosive {what} {state}.")
    });
}

pub fn run_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
<<<<<<< HEAD
    if matches!(command.literals.as_slice(), [root, action] if root == "rustbm" && action == "lag")
    {
=======
    if matches!(command.literals.as_slice(), [root, action] if root == "rustbm" && action == "lag") {
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        lag(host, command);
        return true;
    }
    if matches!(command.literals.as_slice(), [root, action] if root == "rustbm" && (action == "disable" || action == "enable"))
    {
        toggle(host, command);
        return true;
    }
    let on = match command.literals.as_slice() {
        [root, action] if root == "rustbm" && action == "ban" => true,
        [root, action] if root == "rustbm" && action == "unban" => false,
        _ => return false,
    };
    let reply = |host: &mut dyn ServerHost, line: String| {
        let _ = host.commands().feedback(Text::literal(&line));
    };
    let bounds: Option<[i32; 6]> = ["x1", "y1", "z1", "x2", "y2", "z2"]
        .map(|name| int(command, name))
        .into_iter()
        .collect::<Option<Vec<i32>>>()
        .and_then(|v| v.try_into().ok());
    let (Some([x1, y1, z1, x2, y2, z2]), Some(what)) = (bounds, word(command, "what")) else {
        reply(host, USAGE.into());
        return true;
    };
    let Some(dimension) = [
        (DimensionKey::OVERWORLD, 0),
        (DimensionKey::NETHER, -1),
        (DimensionKey::END, 1),
    ]
    .into_iter()
    .find(|(key, _)| *key == command.dimension)
    .map(|(_, number)| number) else {
        reply(
            host,
            "Region protection works in the three vanilla dimensions only.".into(),
        );
        return true;
    };
    let Some(change) = change_of(&what) else {
        reply(host, format!("Unknown protection \"{what}\". Use {WHATS}."));
        return true;
    };
    let region = Region::new(
        dimension,
        block([x1, y1, z1]),
        block([x2, y2, z2]),
        Flags::default(),
    );
    let verb = if on { "set" } else { "cleared" };
    edit(host, |protection| {
        set(protection, region, &change, on);
        format!("Region protection {what} {verb} in the box {x1} {y1} {z1} {x2} {y2} {z2}.")
    });
    true
}
