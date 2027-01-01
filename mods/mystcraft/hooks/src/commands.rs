use crate::ages;
use crate::entities::meteor;
use crate::items::{agebook, linking};
use crate::travel::{self, Flags, Link};
use ex::commands::{Gate, OPERATOR_LEVEL, Rules, gate, permit, toggle};
use ex::linking::options::LinkOptions;
use mod_api::*;
use rekkit_hooks::game::Game;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

const USAGES: &[&str] = &[
    "myst-toggleworldinstability",
    "myst-toggleworldinstability <value:word>",
    "myst-toggleworldinstability <value:word> <dimension:id>",
    "myst-permissions",
    "myst-permissions <player:player>",
    "myst-permissions <player:player> <mode:word> <gate:word> <scope:id>",
    "myst-create",
    "myst-create <slot:number>",
    "myst-create <slot:number> <seed:number>",
    "myst-agebook",
    "myst-agebook <dimension:id>",
    "myst-spawnmeteor",
    "myst-time <verb:word> <value:word>",
    "myst-time <verb:word> <value:word> <dimension:id>",
    "myst-toggledownfall",
    "myst-toggledownfall <dimension:id>",
    "tpx <target:player>",
    "tpx <dimension:id>",
    "tpx <dimension:id> <x:number> <y:number> <z:number>",
    "tpx <subject:player> <target:player>",
    "tpx <subject:player> <dimension:id>",
    "tpx <subject:player> <dimension:id> <x:number> <y:number> <z:number>",
];

static INSTABILITY: AtomicBool = AtomicBool::new(true);
static RULES: Mutex<Option<Rules>> = Mutex::new(None);
static AGE_INSTABILITY: Mutex<BTreeMap<usize, bool>> = Mutex::new(BTreeMap::new());
const INSTABILITY_FILE: &str = "instability.json";

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn instability_enabled() -> bool {
    INSTABILITY.load(Ordering::Relaxed)
}

pub fn instability_enabled_for(slot: usize) -> bool {
    lock(&AGE_INSTABILITY)
        .get(&slot)
        .copied()
        .unwrap_or_else(instability_enabled)
}

pub fn set_instability(on: bool) {
    INSTABILITY.store(on, Ordering::Relaxed);
}

pub fn load(host: &dyn ServerHost) {
    let Some(path) = ages::data_file(host, INSTABILITY_FILE) else {
        return;
    };
    let map = match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
            log::warn!("mystcraft: the age instability table is unreadable: {error}");
            BTreeMap::new()
        }),
        Err(_) => BTreeMap::new(),
    };
    *lock(&AGE_INSTABILITY) = map;
}

fn save(host: &dyn ServerHost, map: &BTreeMap<usize, bool>) -> bool {
    let Some(path) = ages::data_file(host, INSTABILITY_FILE) else {
        return false;
    };
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    serde_json::to_string(map)
        .ok()
        .and_then(|text| std::fs::write(&path, text).ok())
        .is_some()
}

pub fn allowed(player: u128, gate: Gate, dimension: &str) -> bool {
    lock(&RULES)
        .as_ref()
        .is_none_or(|rules| rules.allowed(player, gate, dimension))
}

pub fn register_commands(commands: &mut Vec<Command>) {
    for usage in USAGES {
        let open = usage.starts_with("tpx") && !usage.contains("<subject:");
        commands.push(if open {
            Command::new(usage)
        } else {
            Command::op(usage, OPERATOR_LEVEL)
        });
    }
}

fn say(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(line.into()));
}

fn word(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name)? {
        CommandArgumentValue::String(value) => Some(value.to_lowercase()),
        _ => None,
    }
}

fn qualify(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

fn dimension_arg(command: &CommandInvocation, name: &str) -> Option<String> {
    word(command, name).map(|id| qualify(&id))
}

fn number(command: &CommandInvocation, name: &str) -> Option<f64> {
    match command.argument(name)? {
        CommandArgumentValue::Number(value) => Some(*value),
        _ => None,
    }
}

fn target(command: &CommandInvocation) -> Option<u128> {
    match command.argument("player")? {
        CommandArgumentValue::Player(player) => Some(player.uuid()),
        _ => None,
    }
}

fn book(host: &dyn ServerHost, slot: usize, name: String) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(agebook::ID).ok()?)?;
    let mut stack = ItemStack::new(key, 1)?;
    linking::set_age(&mut stack, slot);
    let link = LinkOptions {
        dimension: ages::dimension(slot),
        name,
        age: Some(slot),
        ..LinkOptions::default()
    };
    linking::set_link(&mut stack, &link);
    Some(stack)
}

fn agebook_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let Some(player) = command.player() else {
        say(host, "Only a player can receive a Descriptive Book.");
        return true;
    };
    let dimension = dimension_arg(command, "dimension").or_else(|| {
        player
            .entity()
            .level(&*host)
            .map(|level| level.dimension_id().to_owned())
    });
    let Some(dimension) = dimension else {
        say(host, "No dimension to make a book for.");
        return true;
    };
    let Some(slot) = ages::slot_of(&dimension) else {
        say(host, format!("{dimension} is not a Mystcraft dimension."));
        return true;
    };
    let Some(spec) = ages::spec(slot) else {
        say(
            host,
            format!("The age in {dimension} has not been created."),
        );
        return true;
    };
    let Some(stack) = book(&*host, slot, spec.name.clone()) else {
        say(host, "The Descriptive Book could not be made.");
        return true;
    };
    let uuid = player.uuid();
    let given = Game::new(host)
        .map(|game| game.with_player(uuid, None))
        .is_some_and(|mut game| {
            let whole = game.stack(&stack);
            game.give_whole(&whole)
        });
    if given {
        say(host, format!("Gave a Descriptive Book for {dimension}."));
    } else {
        say(host, "Your inventory has no room for the Descriptive Book.");
    }
    true
}

fn spawn_meteor(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let (Some(_), Some(entity)) = (command.player(), command.entity) else {
        say(host, "Only a player can spawn a meteor.");
        return true;
    };
    let (Some(at), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        say(host, "The meteor needs a position to fall from.");
        return true;
    };
    let (bottom, height) = Game::at(&mut *host, level).native_world_height();
    let pos = ex::commands::meteor_start(at, bottom + height);
    if !meteor::summon(host, level, pos.map(|v| v as f32), [0.0, -1.0, 0.0]) {
        say(host, "The meteor could not be spawned here.");
        return true;
    }
    say(
        host,
        format!("Meteor spawned at {} {} {}.", pos[0], pos[1], pos[2]),
    );
    true
}

fn levels_for(
    host: &dyn ServerHost,
    command: &CommandInvocation,
    dimension: Option<String>,
) -> Vec<LevelRef> {
    match dimension.as_deref() {
        Some("all") => std::iter::once("minecraft:overworld".to_owned())
            .chain((0..ages::AGES).map(ages::dimension))
            .filter_map(|id| host.level(&id))
            .collect(),
        Some(id) => host.level(id).into_iter().collect(),
        None => command
            .player()
            .and_then(|player| player.entity().level(host))
            .into_iter()
            .collect(),
    }
}

fn time_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let (Some(verb), Some(value)) = (word(command, "verb"), word(command, "value")) else {
        return false;
    };
    if verb != "set" && verb != "add" {
        return false;
    }
    let Some(amount) = ex::commands::time_value(&value) else {
        say(host, format!("{value} is not a time."));
        return true;
    };
    let levels = levels_for(&*host, command, dimension_arg(command, "dimension"));
    if levels.is_empty() {
        say(host, "No loaded dimension to change the time of.");
        return true;
    }
    for level in levels {
        let Some(current) = level.clock_time(&*host) else {
            continue;
        };
        if let Some(time) = ex::commands::time_apply(&verb, current, amount) {
            let _ = level.set_clock_time(host, time);
        }
    }
    say(host, format!("Time {verb} {value}."));
    true
}

fn downfall_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let Some(level) = levels_for(&*host, command, dimension_arg(command, "dimension"))
        .into_iter()
        .next()
    else {
        say(host, "No loaded dimension to change the weather of.");
        return true;
    };
    let raining = level.is_raining(&*host).unwrap_or(false);
    let set = if raining {
        level.set_weather(host, 12000, 0, false, false)
    } else {
        level.set_weather(host, 0, 12000, true, false)
    };
    let dimension = level.dimension_id();
    match (set, raining) {
        (true, true) => say(host, format!("Rain off in {dimension}.")),
        (true, false) => say(host, format!("Rain on in {dimension}.")),
        (false, _) => say(
            host,
            format!("The weather in {dimension} could not be changed."),
        ),
    }
    true
}

fn tpx(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let sender = command.player().map(|player| player.uuid());
    let operator = command.argument("subject").is_some();
    let subject = match command.argument("subject") {
        Some(CommandArgumentValue::Player(player)) => Some(player.uuid()),
        _ => sender,
    };
    let Some(entity) = subject
        .and_then(|uuid| host.player(uuid))
        .map(|p| p.entity())
    else {
        say(host, "tpx needs a player to move.");
        return true;
    };
    let mut to_spawn = false;
    let (dimension, pos) = match command
        .argument("target")
        .or_else(|| command.argument("dimension"))
    {
        Some(CommandArgumentValue::Player(player)) => {
            let Some(who) = host.player(player.uuid()) else {
                say(host, "The target player is not online.");
                return true;
            };
            let (Some(level), Some(at)) =
                (who.entity().level(&*host), who.entity().position(&*host))
            else {
                say(host, "The target player has no position.");
                return true;
            };
            (level.dimension_id().to_owned(), at)
        }
        Some(CommandArgumentValue::String(id)) => {
            let id = qualify(id);
            to_spawn = number(command, "x").is_none();
            let pos = match (
                number(command, "x"),
                number(command, "y"),
                number(command, "z"),
            ) {
                (Some(x), Some(y), Some(z)) => [x, y, z],
                _ => ages::slot_of(&id)
                    .and_then(ages::spawn)
                    .unwrap_or([0.5, 64.0, 0.5]),
            };
            (id.clone(), pos)
        }
        _ => return false,
    };
    if !operator {
        let Some(sender) = sender else {
            return false;
        };
        let from = entity
            .level(&*host)
            .map(|level| level.dimension_id().to_owned())
            .unwrap_or_default();
        if !allowed(sender, Gate::Depart, &from) || !allowed(sender, Gate::Entry, &dimension) {
            say(
                host,
                format!("Your link permissions do not allow travel to {dimension}."),
            );
            return true;
        }
    }
    let link = Link {
        dimension: dimension.clone(),
        pos,
        yaw: 0.0,
        maintain_momentum: false,
        generate_platform: false,
        to_spawn,
    };
    if travel::move_with(host, entity, &link, Flags::default(), None) {
        say(host, format!("Teleported to {dimension}."));
    } else {
        say(host, format!("The teleport to {dimension} was refused."));
    }
    true
}

pub fn run_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["myst-toggleworldinstability"] => {
            let value = word(command, "value");
            let dimension = dimension_arg(command, "dimension").or_else(|| {
                command
                    .player()
                    .and_then(|player| player.entity().level(&*host))
                    .map(|level| level.dimension_id().to_owned())
            });
            let Some(dimension) = dimension else {
                say(host, "No dimension to change the instability of.");
                return true;
            };
            let Some(slot) = ages::slot_of(&dimension) else {
                say(host, format!("{dimension} is not an age."));
                return true;
            };
            let Some(on) = toggle(instability_enabled_for(slot), value.as_deref()) else {
                return false;
            };
            let saved = {
                let mut map = lock(&AGE_INSTABILITY);
                map.insert(slot, on);
                save(&*host, &map)
            };
            if saved {
                say(host, format!("Age instability in {dimension} is now {on}."));
            } else {
                say(
                    host,
                    format!("Age instability in {dimension} is now {on}, but it was not saved."),
                );
            }
            true
        }
        ["myst-permissions"] if command.argument("mode").is_none() => {
            let lines = lock(&RULES)
                .as_ref()
                .map(|rules| {
                    rules.listed(target(command), &|who| {
                        host.player(who)
                            .and_then(|player| player.name(&*host))
                            .unwrap_or_else(|| who.to_string())
                    })
                })
                .unwrap_or_default();
            if lines.is_empty() {
                say(host, "No link permissions are set.");
            }
            for line in lines {
                say(host, line);
            }
            true
        }
        ["myst-permissions"] => {
            let (Some(player), Some(mode), Some(gate_word), Some(scope)) = (
                target(command),
                word(command, "mode"),
                word(command, "gate"),
                word(command, "scope"),
            ) else {
                return false;
            };
            let (Some(allowed), Some(gate)) = (permit(&mode), gate(&gate_word)) else {
                return false;
            };
            let scope = if scope == "minecraft:all" {
                "all".to_owned()
            } else {
                scope
            };
            lock(&RULES)
                .get_or_insert_with(Rules::default)
                .set(player, gate, &scope, allowed);
            say(host, format!("Set {mode} {gate_word} for {scope}."));
            true
        }
        ["myst-create"] => {
            let Some(value) = number(command, "slot") else {
                say(
                    host,
                    format!("Give the age number, 0 to {}.", ages::AGES - 1),
                );
                return true;
            };
            if value.fract() != 0.0 || value < 0.0 || value >= ages::AGES as f64 {
                say(
                    host,
                    format!("Age {value} is out of range, use 0 to {}.", ages::AGES - 1),
                );
                return true;
            }
            let slot = value as usize;
            if ages::spec(slot).is_some() {
                say(host, format!("Age {slot} already exists."));
                return true;
            }
            let seed = match number(command, "seed") {
                Some(given) if given.fract() == 0.0 => given as i64,
                _ => SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_nanos() as i64),
            };
            let spec = ex::age::build(&[], seed);
            match ages::bind_at(&*host, spec, slot) {
                Some(slot) => say(host, format!("Created age {slot}.")),
                None => say(host, format!("Age {slot} could not be created.")),
            }
            true
        }
        ["myst-agebook"] => agebook_command(host, command),
        ["myst-spawnmeteor"] => spawn_meteor(host, command),
        ["myst-time"] => time_command(host, command),
        ["myst-toggledownfall"] => downfall_command(host, command),
        ["tpx"] => tpx(host, command),
        _ => false,
    }
}
