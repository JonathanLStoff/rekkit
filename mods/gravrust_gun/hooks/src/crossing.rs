//! A held block in flight on its way to another level.
//!
//! It goes there as a copy, as in the original. The engine makes and removes an entity only while
//! its level is the one in place, so this takes a few ticks of both levels: the copy is made in
//! the level its holder is in, found there again a tick later, and only then is the one left
//! behind removed. Till then neither of the two moves or lands.

use crate::flying_block::{self, Cargo};
use crate::held::holding;
use crate::logging::first_time;
use crate::replaced;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// There is no copy yet: the old one is held as ever.
    Waiting,
    /// The copy, by UUID, was made and is held, but was not found again yet.
    Copied(u128),
    /// The copy is there: the old one is to be removed.
    Confirmed(u128),
}

#[derive(Clone, Debug)]
struct Crossing {
    holder: u128,
    old: u128,
    to: DimensionKey,
    cargo: Cargo,
    phase: Phase,
}

#[derive(Default)]
struct Crossings(Vec<Crossing>);

impl Crossings {
    fn of_holder(&self, holder: u128) -> bool {
        self.0.iter().any(|crossing| crossing.holder == holder)
    }

    /// Whether `uuid` is the old one or the copy of a crossing.
    fn involves(&self, uuid: u128) -> bool {
        self.0.iter().any(|crossing| {
            crossing.old == uuid
                || matches!(crossing.phase, Phase::Copied(copy) | Phase::Confirmed(copy) if copy == uuid)
        })
    }

    /// Whether `uuid` may neither move nor land: only one of the two may ever do so.
    fn frozen(&self, uuid: u128) -> bool {
        self.0.iter().any(|crossing| match crossing.phase {
            Phase::Waiting => false,
            Phase::Copied(copy) => uuid == copy || uuid == crossing.old,
            Phase::Confirmed(_) => uuid == crossing.old,
        })
    }

    /// Adds `new`, unless one of the same block is under way: with two, each would leave a copy. One
    /// that has not begun only gives way, for its holder lost the block to the new one's.
    fn add(&mut self, new: Crossing) -> bool {
        if self.frozen(new.old) {
            return false;
        }
        self.end_waiting(new.old);
        self.0.push(new);
        true
    }

    fn end_waiting(&mut self, old: u128) {
        self.0
            .retain(|crossing| crossing.old != old || crossing.phase != Phase::Waiting);
    }

    fn reach(&mut self, old: u128, phase: Phase) {
        for crossing in &mut self.0 {
            if crossing.old == old {
                crossing.phase = phase;
            }
        }
    }

    fn end(&mut self, old: u128) {
        self.0.retain(|crossing| crossing.old != old);
    }

    /// Forgets `holder`'s crossings of which no copy was made, except to the level `to`.
    fn cancel_waiting(&mut self, holder: u128, to: Option<DimensionKey>) {
        self.0.retain(|crossing| {
            crossing.holder != holder || crossing.phase != Phase::Waiting || Some(crossing.to) == to
        });
    }

    /// Gives up `holder`'s crossings, unless the copy is known to be there.
    fn abort(&mut self, holder: u128) {
        self.0.retain(|crossing| {
            crossing.holder != holder || matches!(crossing.phase, Phase::Confirmed(_))
        });
    }
}

/// As for `holding`: not to be kept locked across a call into the game.
fn crossings() -> MutexGuard<'static, Crossings> {
    static CROSSINGS: OnceLock<Mutex<Crossings>> = OnceLock::new();
    CROSSINGS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

pub fn of_holder(holder: u128) -> bool {
    crossings().of_holder(holder)
}

pub fn involves(uuid: u128) -> bool {
    crossings().involves(uuid)
}

pub fn frozen(uuid: u128) -> bool {
    crossings().frozen(uuid)
}

/// `holder` is in the level `to`, or with None back where the old one is: a crossing to elsewhere
/// that has not begun does not take place.
pub fn cancel_waiting(holder: u128, to: Option<DimensionKey>) {
    crossings().cancel_waiting(holder, to);
}

/// The old one is free again. A copy not found yet removes itself.
pub fn abort(holder: u128) {
    crossings().abort(holder);
}

/// Sends the block in flight `old`, held by `holder`, to the level `to`, or says why not.
pub fn start(
    host: &mut dyn ServerHost,
    holder: u128,
    (old, entity): (u128, EntityRef),
    to: LevelRef,
) -> Result<(), &'static str> {
    let cargo = flying_block::cargo(host, entity).ok_or("what it carries cannot be read")?;
    let added = crossings().add(Crossing {
        holder,
        old,
        to: to.dimension(),
        cargo,
        phase: Phase::Waiting,
    });
    added.then_some(()).ok_or("it is on its way already")
}

/// What became of a crossing in a level's tick.
pub enum Outcome {
    /// The old one is gone and the copy is held.
    Done,
    /// The holder has moved on: it has to start again.
    Again,
    /// The old one stays in its level.
    Failed(&'static str),
}

/// The next step of every crossing that has one in `level`, which is in place. `point` finds
/// where a holder in `level` holds things, None for one who is not there. Returns the holders whose crossing ended.
pub fn level_tick(
    host: &mut dyn ServerHost,
    level: LevelRef,
    point: impl Fn(&mut dyn ServerHost, LevelRef, u128) -> Option<Result<[f64; 3], &'static str>>,
) -> Vec<(u128, Outcome)> {
    // Its own statement: the lock must be free again before the game is asked anything.
    let list = crossings().0.clone();
    let mut ended = Vec::new();
    for crossing in list {
        let Crossing {
            holder, old, phase, ..
        } = crossing;
        let here = crossing.to == level.dimension();
        let outcome = match phase {
            Phase::Waiting if here => {
                let still = holding().held_by(holder) == Some(old);
                if !still {
                    // Let go in the meantime, and free where it is.
                    crossings().end(old);
                    continue;
                }
                match point(host, level, holder) {
                    None => Outcome::Again,
                    Some(Err(why)) => Outcome::Failed(why),
                    Some(Ok(point)) => match copy(host, level, point, crossing.cargo) {
                        Some(copy) => {
                            crossings().reach(old, Phase::Copied(copy));
                            holding().set_held(holder, Some(copy));
                            log::info!("{old:x} was copied to {copy:x} in the level of {holder:x}");
                            continue;
                        }
                        None => Outcome::Failed("no copy could be made"),
                    },
                }
            }
            Phase::Copied(copy) if here => {
                let there = level.entity_by_uuid(&*host, EntityUuid(copy));
                if there.is_some_and(|there| flying_block::confirm(host, there)) {
                    crossings().reach(old, Phase::Confirmed(copy));
                    continue;
                }
                log::warn!("the copy {copy:x} of {old:x} is gone again: the old one stays");
                Outcome::Failed("its copy did not stay")
            }
            Phase::Confirmed(copy) if !here => {
                let Some(entity) = level.entity_by_uuid(&*host, EntityUuid(old)) else {
                    continue;
                };
                if !flying_block::discard(host, entity) {
                    if first_time("old one stays", old) {
                        log::warn!("{old:x} could not be removed, though {copy:x} replaces it");
                    }
                    continue;
                }
                log::info!("{old:x} removed: {copy:x} is there in its place");
                Outcome::Done
            }
            _ => continue,
        };
        crossings().end(old);
        ended.push((holder, outcome));
    }
    ended
}

/// The old ones whose copy counts.
fn superseded(list: &[Crossing]) -> impl Iterator<Item = u128> {
    list.iter()
        .filter(|crossing| matches!(crossing.phase, Phase::Confirmed(_)))
        .map(|crossing| crossing.old)
}

fn copy(host: &mut dyn ServerHost, level: LevelRef, point: [f64; 3], cargo: Cargo) -> Option<u128> {
    let copy = flying_block::spawn_copy(host, level, point, cargo)?;
    copy.uuid(host)
}

/// Forgets every crossing, so that of each pair one comes back. A copy saved before it was found
/// again removes itself once it is loaded; after that, the old one goes now if it can be reached,
/// else as soon as it is loaded.
pub fn server_stopping(host: &mut dyn ServerHost) {
    let list = std::mem::take(&mut *crossings()).0;
    let mut left = Vec::new();
    for old in superseded(&list) {
        let found = crate::hold::find(&*host, old);
        if !found.is_some_and(|(_, entity)| flying_block::discard(host, entity)) {
            left.push(old);
        }
    }
    replaced::server_stopping(&*host, left);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANN: u128 = 1;
    const OLD: u128 = 10;
    const COPY: u128 = 11;

    fn at(phase: Phase) -> Crossings {
        Crossings(vec![Crossing {
            holder: ANN,
            old: OLD,
            to: DimensionKey::NETHER,
            cargo: Cargo::default(),
            phase,
        }])
    }

    #[test]
    fn at_most_one_of_the_two_is_free() {
        for (phase, old, copy) in [
            (Phase::Waiting, false, false),
            (Phase::Copied(COPY), true, true),
            (Phase::Confirmed(COPY), true, false),
        ] {
            let crossings = at(phase);
            assert_eq!(crossings.frozen(OLD), old, "{phase:?}");
            assert_eq!(crossings.frozen(COPY), copy, "{phase:?}");
        }
    }

    #[test]
    fn a_block_under_way_is_not_sent_a_second_time() {
        let bob = || at(Phase::Waiting).0.remove(0);
        for phase in [Phase::Copied(COPY), Phase::Confirmed(COPY)] {
            let mut crossings = at(phase);
            assert!(!crossings.add(bob()));
            assert_eq!(crossings.0.len(), 1);
            assert_eq!(crossings.0[0].phase, phase);
        }
        // Bob took the block before Ann's crossing began: only his takes place.
        let mut crossings = at(Phase::Waiting);
        assert!(crossings.add(Crossing { holder: 2, ..bob() }));
        assert_eq!(crossings.0.len(), 1);
        assert!(crossings.of_holder(2));
        // The copy goes on once it counts.
        let mut crossings = at(Phase::Confirmed(COPY));
        assert!(crossings.add(Crossing { old: COPY, ..bob() }));
    }

    #[test]
    fn a_stop_leaves_out_the_old_one_only_once_the_copy_counts() {
        for (phase, left_out) in [
            (Phase::Waiting, vec![]),
            (Phase::Copied(COPY), vec![]),
            (Phase::Confirmed(COPY), vec![OLD]),
        ] {
            assert_eq!(superseded(&at(phase).0).collect::<Vec<_>>(), left_out);
        }
    }

    #[test]
    fn a_copy_belongs_to_it_from_when_it_is_made() {
        assert!(!at(Phase::Waiting).involves(COPY));
        assert!(at(Phase::Copied(COPY)).involves(COPY));
        assert!(at(Phase::Confirmed(COPY)).involves(OLD));
    }

    #[test]
    fn only_a_crossing_that_has_not_begun_is_cancelled() {
        let mut waiting = at(Phase::Waiting);
        waiting.cancel_waiting(ANN, Some(DimensionKey::NETHER));
        assert!(waiting.of_holder(ANN));
        waiting.cancel_waiting(ANN, Some(DimensionKey::END));
        assert!(!waiting.of_holder(ANN));
        let mut copied = at(Phase::Copied(COPY));
        copied.cancel_waiting(ANN, None);
        assert!(copied.of_holder(ANN));
    }

    #[test]
    fn giving_up_frees_the_old_one_only_while_the_copy_is_not_sure() {
        for phase in [Phase::Waiting, Phase::Copied(COPY)] {
            let mut crossings = at(phase);
            crossings.abort(ANN);
            assert!(!crossings.involves(OLD), "{phase:?}");
        }
        let mut crossings = at(Phase::Confirmed(COPY));
        crossings.abort(ANN);
        assert!(crossings.frozen(OLD));
        crossings.end(OLD);
        assert!(!crossings.of_holder(ANN));
    }
}
