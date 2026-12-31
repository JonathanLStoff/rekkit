use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use tc::aspect::{ASPECTS, find, shown_name};
use tc::research::{Book, Entry, first_join};
use tc::save::{Knowledge, Warp};
use tc::trees::Dice;

use crate::index;

const FILE_PREFIX: &str = "thaumcraft_4_knowledge_";
const ROOT: &str = "thaumcraft";
const LEVEL: u8 = 2;
const WARP_LIMIT: i32 = 100;
const NONE: &str = "Research does not exist.";
const BAD_ARGS: &str = "Invalid arguments, use /thaumcraft help";

#[derive(PayloadCodec)]
pub struct Known {
    pub json: String,
}

static LIVE: Mutex<BTreeMap<u128, Knowledge>> = Mutex::new(BTreeMap::new());
static MINE: Mutex<Option<Knowledge>> = Mutex::new(None);
static TO_CLIENT: OnceLock<ToClient<Known>> = OnceLock::new();
static BOOK: OnceLock<Book> = OnceLock::new();
static SEED: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn book() -> &'static Book {
    BOOK.get_or_init(|| {
        let mut all = Vec::new();
        for (_, text) in index::RESEARCH {
            match ::serde_json::from_str::<::serde_json::Value>(text) {
                Ok(::serde_json::Value::Array(items)) => all.extend(items),
                _ => log::error!("thaumrust_4: a research book file is damaged"),
            }
        }
        Book::parse(&::serde_json::Value::Array(all).to_string()).unwrap_or_default()
    })
}

pub struct Rolls;

impl Dice for Rolls {
    fn below(&mut self, bound: u32) -> u32 {
        let mut x = SEED.load(Ordering::Relaxed);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        SEED.store(x, Ordering::Relaxed);
        u32::try_from(x % u64::from(bound.max(1))).unwrap_or(0)
    }
}

fn path(uuid: u128) -> Option<ConfigPath> {
    ConfigPath::new(&format!("{FILE_PREFIX}{uuid:032x}.json")).ok()
}

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_client = version.play_to_client_typed::<Known>(
        PayloadId(format!("{}:knowledge", tc::ID)),
        |known, _| {
            if let Ok(know) = ::serde_json::from_str::<Knowledge>(&known.json) {
                *lock(&MINE) = Some(know);
            }
            Ok(())
        },
    );
    let _ = TO_CLIENT.set(to_client);
}

pub fn logged_in(host: &mut dyn ServerHost, uuid: u128) {
    let Some(path) = path(uuid) else {
        return;
    };
    let know = match host.world_data_files().read(&path) {
        Ok(bytes) => match ::serde_json::from_slice::<Knowledge>(&bytes) {
            Ok(know) => know,
            Err(error) => {
                log::error!(
                    "thaumrust_4: knowledge of {uuid:032x} is damaged, not loaded: {error}"
                );
                return;
            }
        },
        Err(ConfigFileError::NotFound) => {
            let mut know = Knowledge::default();
            first_join(&mut know, &mut Rolls);
            know
        }
        Err(error) => {
            log::error!("thaumrust_4: knowledge of {uuid:032x} is not read: {error:?}");
            return;
        }
    };
    lock(&LIVE).insert(uuid, know.clone());
    if !save(host, uuid, &know) {
        return;
    }
    send(host, uuid, &know);
}

fn save(host: &mut dyn ServerHost, uuid: u128, know: &Knowledge) -> bool {
    let Some(path) = path(uuid) else {
        return false;
    };
    let Ok(bytes) = ::serde_json::to_vec(know) else {
        return false;
    };
    match host.world_data_files().write(&path, &bytes) {
        Ok(_) => true,
        Err(error) => {
            log::error!("thaumrust_4: knowledge of {uuid:032x} is not saved: {error:?}");
            false
        }
    }
}

fn send(host: &mut dyn ServerHost, uuid: u128, know: &Knowledge) {
    let (Some(to_client), Some(player)) = (TO_CLIENT.get(), host.player(uuid)) else {
        return;
    };
    let Ok(json) = ::serde_json::to_string(know) else {
        return;
    };
    let _ = to_client.send(host, player, &Known { json });
}

pub fn with<R>(player: u128, read: impl FnOnce(&Knowledge) -> R) -> Option<R> {
    lock(&LIVE).get(&player).map(read)
}

pub fn change<R>(
    host: &mut dyn ServerHost,
    player: u128,
    edit: impl FnOnce(&mut Knowledge) -> R,
) -> Option<R> {
    let (out, know) = {
        let mut live = lock(&LIVE);
        let know = live.get_mut(&player)?;
        let out = edit(know);
        (out, know.clone())
    };
    save(host, player, &know);
    send(host, player, &know);
    Some(out)
}

pub fn knows(player: u128, key: &str) -> bool {
    with(player, |know| know.research.contains(key)).unwrap_or(false)
}

pub fn mine() -> Option<Knowledge> {
    lock(&MINE).clone()
}

pub fn register_commands(commands: &mut Vec<Command>) {
    for usage in [
        "help",
        "research list",
        "research <player:player> all",
        "research <player:player> reset",
        "research <player:player> <what:word>",
        "aspect <player:player> <what:word> <amount:integer>",
        "warp <player:player> set <amount:integer>",
        "warp <player:player> set <amount:integer> <kind:word>",
        "warp <player:player> add <amount:integer>",
        "warp <player:player> add <amount:integer> <kind:word>",
    ] {
        commands.push(Command::op(&format!("{ROOT} {usage}"), LEVEL));
    }
}

fn word(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name)? {
        CommandArgumentValue::String(value) => Some(value.to_lowercase()),
        _ => None,
    }
}

fn int(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name)? {
        CommandArgumentValue::Integer(value) => Some(*value),
        _ => None,
    }
}

fn target(command: &CommandInvocation) -> Option<u128> {
    match command.argument("player")? {
        CommandArgumentValue::Player(player) => Some(player.uuid()),
        _ => None,
    }
}

fn reply(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

pub fn run_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["thaumcraft", "help"] => {
            reply(
                host,
                "Usage: /thaumcraft research [list|<player> all|<player> reset|<player> <key>]",
            );
            reply(
                host,
                "Usage: /thaumcraft aspect <player> <aspect|all> <amount>",
            );
            reply(
                host,
                "Usage: /thaumcraft warp <player> set|add <amount> [PERM|TEMP]",
            );
            true
        }
        ["thaumcraft", "research", "list"] => {
            for entry in book().entries() {
                reply(host, &entry.key);
            }
            true
        }
        ["thaumcraft", "research", "all"] => {
            let Some(player) = target(command) else {
                return false;
            };
            change(host, player, |know| {
                for entry in book().entries() {
                    know.research.insert(entry.key.clone());
                }
            });
            true
        }
        ["thaumcraft", "research", "reset"] => {
            let Some(player) = target(command) else {
                return false;
            };
            change(host, player, |know| {
                know.research.clear();
                for entry in book().entries().iter().filter(|e| e.flags.auto_unlock) {
                    know.research.insert(entry.key.clone());
                }
            });
            true
        }
        ["thaumcraft", "research"] => {
            let (Some(player), Some(key)) = (target(command), word(command, "what")) else {
                reply(host, BAD_ARGS);
                return true;
            };
            if book().get(&key).is_none() {
                reply(host, NONE);
                return true;
            }
            change(host, player, |know| grant_with_parents(book(), &key, know));
            true
        }
        ["thaumcraft", "aspect"] => {
            let (Some(player), Some(what), Some(amount)) = (
                target(command),
                word(command, "what"),
                int(command, "amount"),
            ) else {
                reply(host, BAD_ARGS);
                return true;
            };
            let amount = amount.max(1);
            let tags: Vec<String> = if what == "all" {
                ASPECTS.iter().map(|a| a.tag.to_owned()).collect()
            } else {
                match find(&what).map(|a| a.tag.to_owned()).or_else(|| {
                    ASPECTS
                        .iter()
                        .find(|a| shown_name(a.tag).eq_ignore_ascii_case(&what))
                        .map(|a| a.tag.to_owned())
                }) {
                    Some(tag) => vec![tag],
                    None => {
                        reply(host, "Aspect does not exist.");
                        return true;
                    }
                }
            };
            change(host, player, |know| {
                for tag in tags {
                    know.discovered.insert(tag.clone());
                    *know.pools.entry(tag).or_insert(0) += amount;
                }
            });
            true
        }
        ["thaumcraft", "warp", verb] => {
            let (Some(player), Some(amount)) = (target(command), int(command, "amount")) else {
                reply(host, BAD_ARGS);
                return true;
            };
            let kind = word(command, "kind").unwrap_or_default();
            let set = *verb == "set";
            let amount = if set {
                amount.max(0)
            } else {
                amount.clamp(-WARP_LIMIT, WARP_LIMIT)
            };
            change(host, player, |know| {
                apply_warp(&mut know.warp, set, &kind, amount)
            });
            true
        }
        _ => false,
    }
}

fn apply_warp(warp: &mut Warp, set: bool, kind: &str, amount: i32) {
    let slot = match kind {
        "perm" => &mut warp.permanent,
        "temp" => &mut warp.temporary,
        _ => &mut warp.normal,
    };
    *slot = if set { amount } else { *slot + amount };
    warp.counter = tc::warp::total(warp);
}

fn grant_with_parents(book: &Book, key: &str, know: &mut Knowledge) {
    if know.research.contains(key) {
        return;
    }
    let Some(entry) = book.get(key) else {
        return;
    };
    let linked: Vec<String> = linked(entry);
    for next in &linked {
        grant_with_parents(book, next, know);
    }
    know.research.insert(key.to_owned());
    crate::warp::grant(know, entry.warp);
}

fn linked(entry: &Entry) -> Vec<String> {
    entry
        .parents
        .iter()
        .chain(&entry.hidden_parents)
        .chain(&entry.siblings)
        .cloned()
        .collect()
}
