//! The pranks and what each does (`FlimFlamRegistry`). A file in `pranks` lists the ones it does;
//! one that is on no list does nothing and is passed over.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::enchant::choice::{PRANKS, Prank, Rules, order, unknown};

use super::pranks::{items, mobs, names, places, sounds};

/// Plays the prank on the player; false if it could not, and then nothing has changed.
pub type Action = fn(&mut dyn ServerHost, PlayerRef) -> bool;

/// Pranks by their keys in `ox::enchant::choice::PRANKS`.
pub type Actions = &'static [(&'static str, Action)];

static ACTIONS: [Actions; 5] = [
    items::PRANKS,
    mobs::PRANKS,
    names::PRANKS,
    places::PRANKS,
    sounds::PRANKS,
];

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// Whether there is bad luck at all.
pub fn is_on() -> bool {
    settings().features.flim_flam_enchantment_id > 0
}

/// The pranks there are: none while the enchantment is off.
pub fn pranks() -> &'static [Prank] {
    if is_on() { &PRANKS } else { &[] }
}

fn action(key: &str) -> Option<Action> {
    let mut all = ACTIONS.into_iter().flatten();
    all.find(|(name, _)| *name == key)
        .map(|(_, action)| *action)
}

/// Plays one prank, whatever the luck of the player.
pub fn play(host: &mut dyn ServerHost, player: PlayerRef, prank: &Prank) -> bool {
    let Some(action) = action(prank.key) else {
        return false;
    };
    works(prank.key, || action(host, player))
}

/// One that panics did not work, and the next one is tried.
fn works(key: &str, action: impl FnOnce() -> bool) -> bool {
    catch_unwind(AssertUnwindSafe(action)).unwrap_or_else(|_| {
        log::warn!("Error during flimflam '{key}' execution");
        false
    })
}

/// Plays the first prank that works of those the settings and this luck allow.
pub fn play_any(host: &mut dyn ServerHost, player: PlayerRef, luck: i32) -> Option<&'static Prank> {
    if !is_on() {
        return None;
    }
    let settings = settings();
    let list = &settings.tomfoolery.flim_flam_blacklist;
    warn_of_unknown(list);
    let rules = Rules {
        safe_only: settings.tomfoolery.safe_only,
        list,
        reversed: settings.tomfoolery.reverse_blacklist,
    };
    let level = player.level(&*host)?;
    let order = level.with_random(host, |random| {
        order(luck, rules, |bound| {
            random.next_int_bound(bound).unwrap_or(0)
        })
    })?;
    order.into_iter().find(|prank| play(host, player, prank))
}

/// Once for each new list.
fn warn_of_unknown(list: &[String]) {
    static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    if *seen != list {
        for name in unknown(list) {
            log::warn!("Trying to blacklist unknown flimflam name '{name}'");
        }
        *seen = list.to_vec();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ox::enchant::choice::named;

    #[test]
    fn each_action_is_of_one_prank() {
        let mut keys: Vec<_> = ACTIONS.into_iter().flatten().map(|(key, _)| *key).collect();
        let count = keys.len();
        assert!(keys.iter().all(|key| named(key).is_some()), "{keys:?}");
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count);
    }

    #[test]
    fn one_that_panics_is_passed_over() {
        assert!(works("bane", || true));
        assert!(!works("bane", || false));
        assert!(!works("bane", || panic!("the test means this")));
    }
}
