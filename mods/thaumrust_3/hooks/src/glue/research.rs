//! The research each player has finished (`ResearchManager:358-468`): kept with the player and through death, sent to
//! that player's client only. The rules are in `tc::research::known`.
//!
//! - Server code asks [`is_complete`], and finishes one with [`complete`].
//! - Client code (screens, drawing) asks [`client_known`] and [`client_is_complete`]. They answer as of
//!   the last client tick.
//! - Both take the entries of this game from [`list`].

use super::net;
use super::smelting_bonus::metal_found;
use mod_api::*;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tc::MOD_ID;
use tc::net::Message;
use tc::research::entry::Metal;
use tc::research::known::Known;
use tc::research::list::ResearchList;
use tc::research::research_list;

const KEYS: &str = "keys";

static RESEARCH: OwnerAttachmentType<Arc<Known>> = OwnerAttachmentType::new(
    MOD_ID,
    "research",
    Arc::default,
    AttachmentCodec {
        encode: |known| save(known),
        decode: |saved| load(saved).map(Arc::new),
    },
)
.copy_on_death();

/// JSON in a byte array, as the aura is saved.
fn save(known: &Known) -> Result<Compound, AttachmentError> {
    let bytes = serde_json::to_vec(known).map_err(|error| {
        log::error!("finished research was not saved: {error}");
        AttachmentError::Decode
    })?;
    Ok([(KEYS.into(), Tag::ByteArray(bytes))].into())
}

fn load(saved: &Compound) -> Result<Known, AttachmentError> {
    let Some(Tag::ByteArray(bytes)) = saved.get(&KEYS.into()) else {
        return Err(AttachmentError::Decode);
    };
    serde_json::from_slice(bytes).map_err(|error| {
        log::error!("finished research was not read: {error}");
        AttachmentError::Decode
    })
}

/// The list last built, with the metals it was built for.
static LIST: Mutex<Option<(Vec<Metal>, Arc<ResearchList>)>> = Mutex::new(None);

/// Every research of this game. On both sides; which metals exist can change with the data packs.
pub fn list(host: &dyn Host) -> Arc<ResearchList> {
    let found: Vec<Metal> = Metal::ALL
        .into_iter()
        .filter(|&metal| metal_found(host, metal))
        .collect();
    let mut last = LIST.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((metals, list)) = &*last
        && *metals == found
    {
        return Arc::clone(list);
    }
    let list = Arc::new(research_list(&found));
    *last = Some((found, Arc::clone(&list)));
    list
}

/// What a player finished, on the server. An error if the player is gone or the saved list cannot be read; that list
/// is then left as it is.
fn read(host: &mut dyn ServerHost, player: u128) -> Result<Arc<Known>, AttachmentError> {
    Ok(RESEARCH.get_existing(host, player)?.unwrap_or_default())
}

/// What a player finished, on the server; nothing if that cannot be read.
pub fn known(host: &mut dyn ServerHost, player: u128) -> Arc<Known> {
    read(host, player).unwrap_or_else(|error| {
        log::warn!("the research of a player cannot be read: {error:?}");
        Arc::default()
    })
}

/// Whether the player finished the research, on the server. An unknown key counts as finished.
pub fn is_complete(host: &mut dyn ServerHost, player: u128, key: &str) -> bool {
    let list = list(host);
    known(host, player).is_complete(&list, key)
}

/// Finishes a research for a player and shows the popup on that player's screen. False, and nothing happens, if it
/// already was, or if the player's research cannot be read or written.
pub fn complete(host: &mut dyn ServerHost, player: u128, key: &str) -> bool {
    try_complete(host, player, key).unwrap_or_else(|error| {
        log::error!("research {key} was not finished: {error:?}");
        false
    })
}

/// Finishes every research for a player, without a popup.
pub fn complete_all(host: &mut dyn ServerHost, player: u128) {
    if let Err(error) = obey(host, Order::Give, player, ALL) {
        log::error!("not every research was finished: {error:?}");
    }
}

fn try_complete(
    host: &mut dyn ServerHost,
    player: u128,
    key: &str,
) -> Result<bool, AttachmentError> {
    let mut known = Known::clone(&*read(host, player)?);
    if !known.complete(key) {
        return Ok(false);
    }
    RESEARCH.set(host, player, Arc::new(known))?;
    if let Some(player) = host.player(player) {
        net::to_player(host, player, &Message::ResearchFinished(key.to_owned()));
    }
    Ok(true)
}

/// Adds the research everyone has. The engine sends the whole list to a player who joins.
pub fn logged_in(host: &mut dyn ServerHost, event: &PlayerLoggedInEvent<'_>) {
    let list = list(host);
    let added = read(host, event.player).and_then(|known| {
        let mut known = Known::clone(&*known);
        if known.unlock_auto(&list).is_empty() {
            return Ok(());
        }
        RESEARCH.set(host, event.player, Arc::new(known))
    });
    if let Err(error) = added {
        log::error!("a player did not get the first research: {error:?}");
    }
}

/// What the client's own player finished, as of the last client tick.
static OWN: Mutex<Option<Arc<Known>>> = Mutex::new(None);

fn own() -> MutexGuard<'static, Option<Arc<Known>>> {
    OWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Keeps a copy for code that has only a `&dyn ClientHost`, which cannot read attachments. Empty outside a world.
pub fn client_tick(host: &mut dyn ClientHost) {
    let player = host.local_player().map(|player| player.uuid());
    let known = player.and_then(|player| {
        // The plain key: the owner's one also marks the value, which is the server's to do.
        let known = RESEARCH.key().get_existing(host, Holder::Player(player));
        known.ok().flatten()
    });
    *own() = known;
}

/// What the client's own player finished.
pub fn client_known() -> Arc<Known> {
    own().clone().unwrap_or_default()
}

/// Whether the client's own player finished the research. An unknown key counts as finished.
pub fn client_is_complete(host: &dyn ClientHost, key: &str) -> bool {
    client_known().is_complete(&list(host), key)
}

const COMMANDS: [&str; 3] = [
    "research <player:player> give <key:word>",
    "research <player:player> take <key:word>",
    "research <player:player> list <key:word>",
];

/// The word that stands for every research.
const ALL: &str = "all";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Order {
    Give,
    /// `all` leaves what a first login gives.
    Take,
    List,
}

pub fn commands(event: &mut RegisterCommandsEvent<'_>) {
    for usage in COMMANDS {
        let command = Command::op(&format!("{MOD_ID} {usage}"), 2);
        event.commands.push(command);
    }
}

/// Runs a `research` command; false if it is another one.
pub fn run_command(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> bool {
    let command = &event.command;
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    let Some(order) = order(&words) else {
        return false;
    };
    let answer = match (command.argument("player"), command.argument("key")) {
        (Some(CommandArgumentValue::Player(player)), Some(CommandArgumentValue::String(key))) => {
            obey(host, order, player.uuid(), key)
                .map_err(|error| format!("The research of this player is out of reach: {error:?}"))
        }
        _ => Err("No player or no research".into()),
    };
    let told = match answer {
        Ok(line) => host.commands().feedback(Text::literal(line)),
        Err(line) => host.commands().failure(Text::literal(line)),
    };
    if let Err(error) = told {
        log::error!("a research command was not answered: {error:?}");
    }
    true
}

fn order(words: &[&str]) -> Option<Order> {
    match words {
        [MOD_ID, "research", "give"] => Some(Order::Give),
        [MOD_ID, "research", "take"] => Some(Order::Take),
        [MOD_ID, "research", "list"] => Some(Order::List),
        _ => None,
    }
}

fn obey(
    host: &mut dyn ServerHost,
    order: Order,
    player: u128,
    key: &str,
) -> Result<String, AttachmentError> {
    if order == Order::Give && key != ALL {
        // As a player finishes it, with the popup.
        let new = try_complete(host, player, key)?;
        return Ok(format!(
            "{key}: {}",
            if new { "finished" } else { "already finished" }
        ));
    }
    let list = list(host);
    let before = read(host, player)?;
    let (after, line) = change(&before, &list, order, key);
    if after != *before {
        RESEARCH.set(host, player, Arc::new(after))?;
    }
    Ok(line)
}

/// What the player knows after a command that shows no popup, and its answer.
fn change(known: &Known, list: &ResearchList, order: Order, key: &str) -> (Known, String) {
    let mut after = known.clone();
    let line = match (order, key) {
        (Order::Give, ALL) => {
            let new = list.iter().filter(|entry| after.complete(entry.key));
            format!("finished {} more", new.count())
        }
        (Order::Give, key) => {
            after.complete(key);
            format!("{key}: finished")
        }
        (Order::Take, ALL) => {
            after = Known::default();
            let first = after.unlock_auto(list);
            format!("only the first {} are left", first.len())
        }
        (Order::Take, key) => {
            let left = known.iter().filter(|other| *other != key);
            after = left.map(str::to_owned).collect::<Vec<_>>().into();
            format!("{key}: not finished")
        }
        (Order::List, ALL) => known.iter().collect::<Vec<_>>().join(" "),
        (Order::List, key) if known.contains(key) => format!("{key}: finished"),
        (Order::List, key) => format!("{key}: not finished"),
    };
    (after, line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(keys: &[&str]) -> Known {
        let keys: Vec<String> = keys.iter().map(|key| (*key).to_owned()).collect();
        keys.into()
    }

    #[test]
    fn read_back_from_the_save_in_order() {
        for known in [
            Known::default(),
            known(&["NITOR", "GONE", "ASPECT"]),
            change(
                &Known::default(),
                &research_list(&Metal::ALL),
                Order::Give,
                ALL,
            )
            .0,
        ] {
            assert_eq!(load(&save(&known).unwrap()).unwrap(), known);
        }
    }

    #[test]
    fn a_broken_save_is_an_error() {
        assert!(load(&Compound::default()).is_err());
        let broken = [(KEYS.into(), Tag::ByteArray(b"[\"NIT".to_vec()))].into();
        assert!(load(&broken).is_err());
    }

    #[test]
    fn kept_through_death_and_not_sent_to_everyone() {
        let key = RESEARCH.key();
        assert!(key.copy_on_death);
        assert!(!key.sync);
        assert_eq!((key.namespace, key.name), ("thaumrust_3", "research"));
    }

    #[test]
    fn only_research_commands_are_ours() {
        for (word, expected) in [
            ("give", Some(Order::Give)),
            ("take", Some(Order::Take)),
            ("list", Some(Order::List)),
            ("drop", None),
        ] {
            assert_eq!(order(&["thaumrust_3", "research", word]), expected);
        }
        assert_eq!(order(&["railcraft", "research", "give"]), None);
        assert_eq!(order(&["thaumrust_3", "node", "list"]), None);
        assert_eq!(order(&["thaumrust_3"]), None);
    }

    #[test]
    fn give_all_adds_the_whole_list() {
        let list = research_list(&[]);
        let (after, line) = change(&known(&["NITOR"]), &list, Order::Give, ALL);
        assert!(list.iter().all(|entry| after.contains(entry.key)));
        assert_eq!(after.iter().count(), list.len());
        assert_eq!(line, format!("finished {} more", list.len() - 1));
    }

    #[test]
    fn take_all_leaves_what_a_first_login_gives() {
        let list = research_list(&[]);
        let mut first = Known::default();
        first.unlock_auto(&list);
        let (after, _) = change(&known(&["NITOR", "GONE"]), &list, Order::Take, ALL);
        assert_eq!(after, first);
        assert_eq!(after.iter().count(), 18);
    }

    #[test]
    fn take_one_leaves_the_others() {
        let list = research_list(&[]);
        let before = known(&["ASPECT", "NITOR", "GONE"]);
        let take = |key| change(&before, &list, Order::Take, key).0;
        assert_eq!(take("NITOR"), known(&["ASPECT", "GONE"]));
        assert_eq!(take("GONE"), known(&["ASPECT", "NITOR"]));
        assert_eq!(take("NOPE"), before);
    }

    #[test]
    fn list_names_what_is_finished_and_changes_nothing() {
        let list = research_list(&[]);
        let before = known(&["ASPECT", "NITOR"]);
        for (key, line) in [
            (ALL, "ASPECT NITOR"),
            ("NITOR", "NITOR: finished"),
            ("TALLOW", "TALLOW: not finished"),
        ] {
            let answer = change(&before, &list, Order::List, key);
            assert_eq!(answer, (before.clone(), line.to_owned()));
        }
    }
}
