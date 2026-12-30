//! The lids of the chests golems use. A lid stays up as long as anyone has the chest open: a golem that is done
//! does not shut it for a player or for another golem.

use crate::glue::blocks::held::{self, Queue};
use crate::glue::blocks::hungry_chest;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::hungry_chest::BLOCK as HUNGRY_CHEST;
use tc::marker::Pos;

const CHESTS: [&str; 2] = ["minecraft:chest", "minecraft:trapped_chest"];
/// The block event with the number of those who look into a chest.
const CHEST_VIEWERS: i32 = 1;

/// A chest that a golem, by its entity id, holds open.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Open<L> {
    golem: u32,
    level: L,
    pos: Pos,
}

/// A golem that left at the time `since` while it held a chest open.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Left {
    golem: u32,
    since: i64,
}

static OPEN: Mutex<Vec<Open<LevelRef>>> = Mutex::new(Vec::new());
/// The chests of golems that died or were unloaded, until `tick` shuts them: a golem may leave while its chunk
/// is being unloaded, when the world is not to be changed. Each with its golem and the time it left.
static LEFT_OPEN: Mutex<Queue<Left>> = Mutex::new(Queue::new());
/// Every part of a level ticks once a tick: a chest that none held for this long was unloaded.
const UNLOADED: i64 = 20;

/// Never held while the world changes.
fn open() -> MutexGuard<'static, Vec<Open<LevelRef>>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `entity_leave_level`.
pub fn left(host: &dyn ServerHost, event: &EntityLeaveLevelEvent<'_>) {
    let gone = forget(&mut open(), event.entity);
    if gone.is_empty() {
        return;
    }
    let since = time(host, host.level(event.dimension));
    let mut left = held::lock(&LEFT_OPEN);
    for Open { golem, pos, .. } in gone {
        left.push(event.dimension, pos, Left { golem, since });
    }
}

fn time(host: &dyn ServerHost, level: Option<LevelRef>) -> i64 {
    level.and_then(|level| level.game_time(host)).unwrap_or(0)
}

/// The end of a level's tick: shuts what the golems that left held open, in the chunks this part of the level
/// holds. A chest that was unloaded has no lid up when it comes back.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let now = time(host, Some(level));
    for (pos, Left { golem, since }) in held::take(host, level, &LEFT_OPEN) {
        if is_up(since, now) {
            move_lid_of(host, level, golem, pos, false);
        }
    }
}

/// Whether the lid of a chest whose golem left at `since` is still up.
fn is_up(since: i64, now: i64) -> bool {
    now - since <= UNLOADED
}

/// `server_stopped`.
pub fn stopped() {
    open().clear();
    held::lock(&LEFT_OPEN).clear();
}

/// Takes out what a golem holds open.
fn forget<L>(held: &mut Vec<Open<L>>, golem: u32) -> Vec<Open<L>> {
    held.extract_if(.., |open| open.golem == golem).collect()
}

fn holding<L: PartialEq>(held: &[Open<L>], level: L, pos: Pos) -> usize {
    let here = held.iter().filter(|it| it.level == level && it.pos == pos);
    here.count()
}

/// How many golems hold the chest at `pos` open.
pub fn golems_at(level: LevelRef, pos: Pos) -> usize {
    holding(&open(), level, pos)
}

/// Notes that a golem opens or shuts a chest. How many golems hold it open besides this one time.
fn note<L: PartialEq>(held: &mut Vec<Open<L>>, this: Open<L>, opens: bool) -> usize {
    if !opens && let Some(at) = held.iter().position(|other| *other == this) {
        held.swap_remove(at);
    }
    let same = |other: &&Open<L>| other.level == this.level && other.pos == this.pos;
    let others = held.iter().filter(same).count();
    if opens {
        held.push(this);
    }
    others
}

/// A golem opens a chest, or is done with it. The chest sounds only when its lid moves; a hungry chest does that
/// itself. False if there is no chest.
pub fn move_lid(
    host: &mut dyn ServerHost,
    level: LevelRef,
    golem: EntityRef,
    pos: Pos,
    opens: bool,
) -> bool {
    move_lid_of(host, level, golem.id(), pos, opens)
}

fn move_lid_of(
    host: &mut dyn ServerHost,
    level: LevelRef,
    golem: u32,
    pos: Pos,
    opens: bool,
) -> bool {
    let block = level.block(host, pos);
    let id = block.map(|block| block.id(host));
    let hungry = id.as_deref() == Some(HUNGRY_CHEST);
    let vanilla = id.as_deref().is_some_and(|id| CHESTS.contains(&id));
    let chest = block.filter(|_| hungry || vanilla);
    if chest.is_none() && opens {
        return false;
    }
    let golems = note(&mut open(), Open { golem, level, pos }, opens);
    let Some(block) = chest else {
        return false;
    };
    let players = host
        .block_entity(level, pos)
        .and_then(|chest| chest.viewers(host))
        .map_or(0, |players| players.len());
    let others = golems + players;
    if hungry {
        let players = u32::try_from(players).unwrap_or(u32::MAX);
        hungry_chest::set_viewers(level, pos, golems + usize::from(opens), players);
        return true;
    }
    let viewers = i32::try_from(others).unwrap_or(i32::MAX - 1) + i32::from(opens);
    level.block_event(host, pos, block, CHEST_VIEWERS, viewers);
    if others > 0 {
        return true;
    }
    let sound = if opens {
        "minecraft:block.chest.open"
    } else {
        "minecraft:block.chest.close"
    };
    let drawn = level.with_random(host, |random| random.next_float());
    let at = pos.map(|v| f64::from(v) + 0.5);
    let pitch = 0.9 + 0.1 * drawn.unwrap_or(0.5);
    level.play_sound(host, sound, at, SoundSource::Blocks, 0.5, pitch);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by(golem: u32, level: u8, x: i32) -> Open<u8> {
        let pos = [x, 64, 0];
        Open { golem, level, pos }
    }

    #[test]
    fn the_last_golem_to_leave_shuts_the_lid() {
        let mut held = Vec::new();
        assert_eq!(note(&mut held, by(1, 0, 5), true), 0);
        assert_eq!(note(&mut held, by(2, 0, 5), true), 1);
        assert_eq!(note(&mut held, by(1, 0, 5), false), 1);
        assert_eq!(note(&mut held, by(2, 0, 5), false), 0);
        assert!(held.is_empty());
    }

    #[test]
    fn a_golem_that_leaves_shuts_its_own_chests_only() {
        let mut held = vec![by(1, 0, 5), by(2, 0, 5), by(1, 0, 9)];
        let gone = forget(&mut held, 1);
        assert_eq!(gone, [by(1, 0, 5), by(1, 0, 9)]);
        assert_eq!(held, [by(2, 0, 5)]);
        // The other golem still looks into the first; nobody into the second.
        let others: Vec<_> = gone
            .into_iter()
            .map(|it| note(&mut held, it, false))
            .collect();
        assert_eq!(others, [1, 0]);
        assert_eq!(held, [by(2, 0, 5)]);
        assert!(forget(&mut held, 1).is_empty());
    }

    #[test]
    fn each_part_of_a_level_shuts_its_own_chests() {
        let queue = Mutex::new(Queue::new());
        held::tests::each_part_works_its_own(&queue, || Left { golem: 1, since: 0 });
    }

    #[test]
    fn a_chest_that_was_unloaded_has_no_lid_up() {
        assert!(is_up(100, 100) && is_up(100, 101));
        assert!(!is_up(100, 500));
    }

    #[test]
    fn other_chests_and_other_levels_do_not_count() {
        let mut held = vec![by(1, 0, 5), by(2, 1, 6)];
        assert_eq!(note(&mut held, by(3, 0, 6), true), 0);
        assert_eq!(note(&mut held, by(3, 0, 6), false), 0);
        assert_eq!(held.len(), 2);
        let at = |level, x| holding(&held, level, [x, 64, 0]);
        assert_eq!([at(0, 5), at(1, 6), at(0, 6)], [1, 1, 0]);
    }
}
