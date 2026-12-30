use blood_magic::network::{Payment, SoulNetwork, orb_capacity};
use blood_magic::world::Owner;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;

use super::network;

const ROOT: &str = "bloodmagic";

const LEVEL: u8 = 3;

const UNBIND_LEVEL: u8 = 2;
const NAMESPACE: &str = "blood_magic:";

const OWNER: &str = "owner";
const OWNER_NAME: &str = "owner_name";
const VERBS: [&str; 6] = ["syphon", "add", "set", "get", "fill", "cap"];

const AMOUNT_VERBS: [&str; 3] = ["syphon", "add", "set"];

const HELP: [(&str, &str); 6] = [
    (
        "syphon",
        "Removes the given amount of LP from the given player's LP network.",
    ),
    (
        "add",
        "Adds the given amount of LP to the given player's LP network. Follows standard LP gain rules.",
    ),
    ("set", "Sets the given player's LP to the given amount."),
    (
        "get",
        "Returns the amount of LP in the given player's LP network.",
    ),
    ("fill", "Fills the given player's LP network to 2147483647."),
    (
        "cap",
        "Fills the given player's LP network to the max that their highest Blood Orb can store.",
    ),
];
const BIND_USAGES: [&str; 5] = [
    "bind",
    "bind help",
    "bind <flag:boolean>",
    "bind <flag:boolean> <player:player>",
    "bind <player:player>",
];
const ORB_USAGES: [&str; 7] = [
    "orb",
    "orb help",
    "orb set",
    "orb set <player:player>",
    "orb set <player:player> <tier:integer>",
    "orb get",
    "orb get <player:player>",
];

const HELP_LINES: [&str; 4] = [
    "Bind - /bind <player>",
    "Help - /bloodmagic help",
    "Network - /bloodmagic network [syphon|add|get|fill|cap] player [amount]",
    "Orb - /bloodmagic orb [set|get] player [tier]",
];
const ARG_MISSING: &str = "Not enough arguments";

const NOT_LOADED: &str = "The soul network is not loaded yet";

const PLAYER_MISSING: &str = "You must specify which player you wish to perform this action on.";

const BOUND: &str = "Item successfully bound!";

const UNBOUND: &str = "Unbinding successful";

const ITEM_UNBOUND: &str = "Item successfully unbound!";
const NOT_UNBINDABLE: &str = "Item cannot be unbound";

const SUCCESS: &str = "Executed successfully";

const ORB_HELP: &str = "Used to set or get the Player's max Blood Orb tier.";

pub fn register_commands(commands: &mut Vec<Command>) {
    for verb in VERBS {
        commands.push(Command::op(&format!("{ROOT} network {verb}"), LEVEL));
        commands.push(Command::op(
            &format!("{ROOT} network {verb} <player:player>"),
            LEVEL,
        ));
        if AMOUNT_VERBS.contains(&verb) {
            commands.push(Command::op(
                &format!("{ROOT} network {verb} <player:player> <amount:integer>"),
                LEVEL,
            ));
        }
    }
    for usage in BIND_USAGES.iter().chain(ORB_USAGES.iter()) {
        commands.push(Command::op(&format!("{ROOT} {usage}"), LEVEL));
    }
    commands.push(Command::op(&format!("{ROOT} help"), LEVEL));
    commands.push(Command::op("unbind", UNBIND_LEVEL));
}

pub fn run_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["unbind"] => unbind(host, command),
        [ROOT, "help"] => help(host),
        [ROOT, "bind", "help"] | [ROOT, "orb", "help"] | [ROOT, "orb"] => true,
        [ROOT, "bind"] => bind(host, command),
        [ROOT, "orb", verb] => orb(host, command, verb),
        [ROOT, "network", verb] => network_verb(host, command, verb),
        _ => false,
    }
}

fn network_verb(host: &mut dyn ServerHost, command: &CommandInvocation, verb: &str) -> bool {
    let Some(help) = HELP.iter().find(|(v, _)| *v == verb).map(|(_, text)| *text) else {
        return false;
    };
    let Some((uuid, name)) = target(&*host, command) else {
        reply(host, help);
        return true;
    };
    if AMOUNT_VERBS.contains(&verb) && command.argument("amount").is_none() {
        reply(host, ARG_MISSING);
        return true;
    }

    let amount = int(command, "amount").unwrap_or(0);
    let owner = Owner(uuid);
    let done = match verb {
        "get" => network::read(|net| format!("Current Essence: {}LP", net.lp(owner))),
        "syphon" => network::update(|net| net.syphon_or_hurt(owner, amount)).map(|paid| {

            if let Payment::Hurt { amount: hurt } = paid {
                hurt_player(host, uuid, hurt);
            }
            format!("Successfully syphoned {amount} LP from {name}.")
        }),
        "add" => network::update(|net| {
            let cap = orb_capacity(net.max_orb(owner));
            net.add_from_orb(owner, amount, cap);
        })
        .map(|_| format!("Successfully added {amount} LP to {name}'s LP network.")),
        "set" => network::update(|net| set_lp(net, owner, amount))
            .map(|_| format!("Successfully set {name}'s LP network to {amount} LP.")),
        "fill" => network::update(|net| set_lp(net, owner, i32::MAX))
            .map(|_| format!("Successfully filled {name}'s LP network.")),
        _ => network::update(|net| {
            let cap = orb_capacity(net.max_orb(owner));
            set_lp(net, owner, cap);
        })
        .map(|_| format!("Successfully capped off {name}'s LP network.")),
    };
    reply(host, done.as_deref().unwrap_or(NOT_LOADED));
    true
}

fn bind(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let Some(runner) = command.player() else {
        reply(host, PLAYER_MISSING);
        return true;
    };
    let flag = match command.argument("flag") {
        Some(CommandArgumentValue::Boolean(flag)) => Some(*flag),
        _ => None,
    };

    let (owner, name) = match (flag, target(&*host, command)) {
        (None, Some(found)) => found,
        _ => (runner.uuid(), runner.name(&*host).unwrap_or_default()),
    };
    let line = if flag.unwrap_or(true) {
        bind_held(host, runner.uuid(), Owner(owner), &name).then_some(BOUND)
    } else {
        unbind_held(host, runner.uuid()).then_some(UNBOUND)
    };
    if let Some(line) = line {
        reply(host, line);
    }
    true
}

fn unbind(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let Some(runner) = command.player() else {
        reply(host, PLAYER_MISSING);
        return true;
    };
    let line = if unbind_held(host, runner.uuid()) {
        ITEM_UNBOUND
    } else {
        NOT_UNBINDABLE
    };
    reply(host, line);
    true
}

fn orb(host: &mut dyn ServerHost, command: &CommandInvocation, verb: &str) -> bool {
    if !matches!(verb, "set" | "get") {
        return false;
    }
    let Some((uuid, _)) = target(&*host, command) else {
        reply(host, ORB_HELP);
        return true;
    };
    let owner = Owner(uuid);
    let done = if verb == "get" {
        network::read(|net| format!("Current Tier: {}", net.max_orb(owner)))
    } else {
        let Some(tier) = int(command, "tier") else {
            reply(host, ARG_MISSING);
            return true;
        };

        network::update(|net| {
            let tier = u8::try_from(tier.max(0)).unwrap_or(u8::MAX);
            let tier = tier.max(net.max_orb(owner));
            net.set_max_orb(owner, tier);
        })
        .map(|_| SUCCESS.to_owned())
    };
    reply(host, done.as_deref().unwrap_or(NOT_LOADED));
    true
}

fn help(host: &mut dyn ServerHost) -> bool {
    for line in HELP_LINES {
        reply(host, line);
    }
    true
}

fn bind_held(host: &mut dyn ServerHost, runner: u128, owner: Owner, name: &str) -> bool {
    let Some((item, mut stack)) = held(host, runner) else {
        return false;
    };
    if !network::bind(&mut stack, &item, owner, name, true) {
        return false;
    }
    set_held(host, runner, &stack);
    true
}

fn unbind_held(host: &mut dyn ServerHost, runner: u128) -> bool {
    let Some((item, mut stack)) = held(host, runner) else {
        return false;
    };
    if !item.starts_with(NAMESPACE) || network::owner_of(&stack).is_none() {
        return false;
    }
    bridge::remove_custom_data(&mut stack, OWNER);
    bridge::remove_custom_data(&mut stack, OWNER_NAME);
    set_held(host, runner, &stack);
    true
}

fn held(host: &mut dyn ServerHost, runner: u128) -> Option<(String, ItemStack)> {
    let game = Game::new(host)?.with_player(runner, None);
    let entity = game.level.entity_by_uuid(&*game.host, EntityUuid(runner))?;
    let stack = game
        .host
        .living(entity)?
        .equipment(&*game.host, EquipmentSlot::MainHand)?;
    Some((game.item_id(stack.item()), stack))
}

fn set_held(host: &mut dyn ServerHost, runner: u128, stack: &ItemStack) {
    if let Some(game) = Game::new(host) {
        let mut game = game.with_player(runner, None);
        let new = game.stack(stack);
        game.set_held(&new);
    }
}

fn hurt_player(host: &mut dyn ServerHost, uuid: u128, amount: f32) {
    if let Some(game) = Game::new(host) {
        network::hurt(&mut game.with_player(uuid, None), amount);
    }
}

fn set_lp(net: &mut SoulNetwork, owner: Owner, amount: i32) {
    let lp = net.lp(owner);
    net.syphon(owner, lp);
    net.add_from_orb(owner, amount, amount);
}

fn target(host: &dyn ServerHost, command: &CommandInvocation) -> Option<(u128, String)> {
    let CommandArgumentValue::Player(player) = command.argument("player")? else {
        return None;
    };
    Some((player.uuid(), player.name(host).unwrap_or_default()))
}

fn int(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name)? {
        CommandArgumentValue::Integer(value) => Some(*value),
        _ => None,
    }
}

fn reply(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}
