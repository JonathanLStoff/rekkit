//! What a hand mirror hears of a partner in another dimension, or that another part of the server holds. The
//! question and the stacks go as errands (`magic_mirror_errands`); the answers wait here until the part that holds the player ticks.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use mod_api::*;
use tc::magic_mirror::Place;

use super::magic_mirror_errands::{self as errands, BACK_AFTER, Kind};
use super::{hand_mirror_screen, held};

/// A player who used a hand mirror linked to `link`.
struct Call {
    player: u128,
    link: Place,
    since: Instant,
    /// Whether there is a mirror, once that is known.
    stands: Option<bool>,
}

static CALLS: Mutex<Vec<Call>> = Mutex::new(Vec::new());

/// Do not hold it while the world changes.
fn calls() -> MutexGuard<'static, Vec<Call>> {
    CALLS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `server_stopped`.
pub fn stopped() {
    calls().clear();
}

/// The block a player is in.
pub fn place_of(host: &dyn ServerHost, player: PlayerRef) -> Option<Place> {
    let at = player.entity().position(host)?;
    let pos = at.map(|at| at.floor() as i32);
    Some(Place::new(host.dimension(), pos))
}

/// Asks whether there is a mirror at `link`, which this part cannot reach. The screen opens with the answer, or
/// the link breaks.
pub fn ask(host: &mut dyn ServerHost, player: PlayerRef, link: &Place) {
    let Some(from) = place_of(host, player) else {
        return;
    };
    if errands::is_away(host, link) && note(&mut calls(), player.uuid(), link) {
        errands::post(link, Kind::Ask(player.uuid()), from, None);
    }
}

/// Notes a question. False if the player already waits for its answer: a held button asks again and again.
fn note(calls: &mut Vec<Call>, player: u128, link: &Place) -> bool {
    calls.retain(|call| call.since.elapsed() <= BACK_AFTER);
    let asked = calls
        .iter()
        .any(|call| call.player == player && call.link == *link);
    if !asked {
        calls.push(Call {
            player,
            link: link.clone(),
            since: Instant::now(),
            stands: None,
        });
    }
    !asked
}

/// The answer to `Kind::Ask`. One that nobody waits for is dropped.
pub fn answered(player: u128, link: &Place, stands: bool) {
    answer(&mut calls(), player, link, stands);
}

fn answer(calls: &mut [Call], player: u128, link: &Place, stands: bool) {
    let mut calls = calls.iter_mut();
    if let Some(call) = calls.find(|call| call.player == player && call.link == *link) {
        call.stands = Some(stands);
    }
}

/// A stack found no mirror at `link`: the player hears that without having asked.
pub fn broken(player: u128, link: &Place) {
    let mut calls = calls();
    note(&mut calls, player, link);
    answer(&mut calls, player, link, false);
}

/// Takes the answers to the players that are `held`. The others wait for the part that has them, for a while.
fn take(calls: &mut Vec<Call>, held: impl Fn(u128) -> bool) -> Vec<(u128, Place, bool)> {
    calls.retain(|call| call.since.elapsed() <= BACK_AFTER);
    calls
        .extract_if(.., |call| call.stands.is_some() && held(call.player))
        .map(|call| (call.player, call.link, call.stands == Some(true)))
        .collect()
}

/// Gives the players of this part their answers. Call it once per tick of the level.
pub fn tick(host: &mut dyn ServerHost) {
    let answers = take(&mut calls(), |player| held::holds_player(&*host, player));
    for (player, link, stands) in answers {
        let Some(player) = host.player(player) else {
            continue;
        };
        if !stands {
            hand_mirror_screen::forget_link(host, player, &link);
        } else if let Some(mirror) = in_hand(&*host, player, &link) {
            hand_mirror_screen::open(host, player, &mirror);
        }
    }
}

/// The hand mirror linked to `link` that the player still holds.
fn in_hand(host: &dyn Host, player: PlayerRef, link: &Place) -> Option<ItemStack> {
    let living = host.living(player.entity())?;
    [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .filter_map(|slot| living.equipment(host, slot))
        .find(|stack| hand_mirror_screen::is_linked(host, stack, link))
}

/// A stack that could not go is thrown to its player, or falls at `at`, where they sent it from.
pub fn give_back(host: &mut dyn ServerHost, player: u128, at: &Place, saved: &Compound) {
    let Some(mut stack) = ItemStack::from_nbt(&*host, saved) else {
        log::error!("what a hand mirror sent from {at:?} is no item any more: {saved:?}");
        return;
    };
    if held::holds_player(&*host, player)
        && let Some(player) = host.player(player)
    {
        match player.drop_stack(host, stack.clone(), false) {
            Ok(None) => return,
            Ok(Some(left)) => stack = left,
            Err(error) => log::warn!("a hand mirror's stack was not thrown: {error:?}"),
        }
    }
    let Some(level) = host.level(&at.dimension) else {
        log::error!("what a hand mirror sent from {at:?} is lost: its level is gone");
        return;
    };
    if let Err(error) = level.pop_resource(host, at.pos, stack) {
        log::error!("what a hand mirror sent from {at:?} is lost: {error:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(x: i32) -> Place {
        Place::new("test:split", [x, 64, 0])
    }

    #[test]
    fn each_part_answers_its_own_players() {
        let mut calls = Vec::new();
        assert!(note(&mut calls, 1, &link(20)));
        assert!(note(&mut calls, 2, &link(20)));
        assert!(take(&mut calls, |_| true).is_empty());
        answer(&mut calls, 1, &link(20), true);
        answer(&mut calls, 2, &link(20), false);
        assert_eq!(take(&mut calls, |who| who == 2), [(2, link(20), false)]);
        assert!(take(&mut calls, |who| who == 2).is_empty());
        assert_eq!(take(&mut calls, |who| who == 1), [(1, link(20), true)]);
    }

    #[test]
    fn a_held_button_asks_once_until_the_answer() {
        let mut calls = Vec::new();
        assert!(note(&mut calls, 1, &link(20)));
        assert!(!note(&mut calls, 1, &link(20)));
        assert!(note(&mut calls, 1, &link(40)));
        answer(&mut calls, 1, &link(20), true);
        assert_eq!(take(&mut calls, |_| true).len(), 1);
        assert!(note(&mut calls, 1, &link(20)));
        // Nobody asked for this one.
        answer(&mut calls, 3, &link(20), true);
        assert!(take(&mut calls, |_| true).is_empty());
    }
}
