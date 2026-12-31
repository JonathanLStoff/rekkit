//! Who an owner lets at their tesseracts and plates: the friends list of CoFHCore's `RegistrySocial`, kept with
//! the save, and its command `/cofh friend`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use mod_api::*;
use thermal::tesseract::Access;

const FILE: &str = "friends.json";

/// Each owner's friends, by their names in lower case as the original keeps them.
type Friends = BTreeMap<String, BTreeSet<String>>;

static FRIENDS: Mutex<Option<Friends>> = Mutex::new(None);

fn friends<R>(host: &dyn ServerHost, f: impl FnOnce(&mut Friends) -> R) -> Option<R> {
    let mut guard = FRIENDS.lock().ok()?;
    Some(f(guard.get_or_insert_with(|| super::read_saved(host, FILE))))
}

/// Forgets the lists: another save may open next.
pub fn stopped() {
    if let Ok(mut guard) = FRIENDS.lock() {
        *guard = None;
    }
}

/// An owner as the blocks keep it: the player's id.
pub fn owner_of(player: u128) -> String {
    format!("{player:032x}")
}

/// Whether `player` is on the friends list of `owner`.
fn is_friend(host: &dyn ServerHost, owner: &str, player: u128) -> bool {
    let name = host.player(player).and_then(|player| player.name(host));
    name.is_some_and(|name| {
        let name = name.to_lowercase();
        friends(host, |all| {
            all.get(owner).is_some_and(|list| list.contains(&name))
        }) == Some(true)
    })
}

/// `TileCoFHBase.canPlayerAccess`: anyone on a public block, else its owner, and on a `Friends` one the owner's
/// friends.
pub fn allowed(host: &dyn ServerHost, access: Access, owner: &str, player: u128) -> bool {
    access.is_public()
        || owner == owner_of(player)
        || (access == Access::Friends && is_friend(host, owner, player))
}

/// The usages of `/cofh friend`, for every player.
pub fn register_commands(commands: &mut Vec<Command>) {
    commands.push(Command::new("cofh friend add <name:word>"));
    commands.push(Command::new("cofh friend remove <name:word>"));
    commands.push(Command::new("cofh friend list"));
}

/// Runs `/cofh friend`; false for another command. The answers are the original's (`info.cofh.command.friend`).
pub fn run_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    let ["cofh", "friend", action] = words[..] else {
        return false;
    };
    let Some(player) = command.player() else {
        let _ = host
            .commands()
            .feedback(Text::literal("Only a player has friends."));
        return true;
    };
    let owner = owner_of(player.uuid());
    let name = match command.argument("name") {
        Some(CommandArgumentValue::String(name)) => name.as_str(),
        _ => "",
    };
    let valid = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let answer = if action == "list" {
        let list = friends(host, |all| all.get(&owner).cloned())
            .flatten()
            .unwrap_or_default();
        let list: Vec<String> = list.into_iter().collect();
        format!("Friends List: {}", list.join(", "))
    } else if !valid {
        "§4Sorry, that is not a valid username.".to_string()
    } else {
        let key = name.to_lowercase();
        let done = friends(host, |all| {
            let list = all.entry(owner).or_default();
            let changed = if action == "add" {
                list.insert(key)
            } else {
                list.remove(&key)
            };
            if changed {
                super::write_saved(host, FILE, all);
            }
            changed
        }) == Some(true);
        match (action, done) {
            // One who is on the list already is added again without a word of it.
            ("add", _) => format!("§e{name}§2 successfully added to your friends list."),
            (_, true) => format!("§e{name}§2 successfully removed from your friends list."),
            _ => format!("§e{name}§4 was not your friend."),
        }
    };
    let _ = host.commands().feedback(Text::literal(&answer));
    true
}
