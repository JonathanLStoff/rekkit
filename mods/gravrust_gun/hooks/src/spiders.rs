//! On 25 December a spider that was held spins whenever it is in the air.

use crate::held::{Sightings, holding};
use crate::hold::is_one_of;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

const SPIDERS: [&str; 2] = ["minecraft:spider", "minecraft:cave_spider"];
const SECONDS_A_DAY: u64 = 86_400;

#[derive(Default)]
struct Spinning {
    /// Whether the server started on 25 December.
    christmas: bool,
    /// The spiders that were held, by UUID, and whether each was turned on the last tick.
    spiders: HashMap<u128, bool>,
    seen: Sightings,
}

/// Do not keep it locked across a call into the game, like `holding`.
fn spinning() -> MutexGuard<'static, Spinning> {
    static SPINNING: OnceLock<Mutex<Spinning>> = OnceLock::new();
    SPINNING
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Looks at the date, which counts until the server stops, as in the original.
pub fn server_started() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    *spinning() = Spinning {
        christmas: is_christmas(now),
        ..Spinning::default()
    };
}

pub fn server_stopped() {
    *spinning() = Spinning::default();
}

/// Whether `seconds` after the start of 1970 it is 25 December in UTC: std knows no time zone.
fn is_christmas(seconds: u64) -> bool {
    let mut day = seconds / SECONDS_A_DAY;
    let mut year = 1970;
    while day >= days_in(year) {
        day -= days_in(year);
        year += 1;
    }
    // 31 December is the last day of any year, so this holds in leap years too.
    days_in(year) - day == 7
}

fn days_in(year: u64) -> u64 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    if leap { 366 } else { 365 }
}

/// Where a spinning spider faces at a world time, in degrees: once around in five ticks.
fn angle(time: i64) -> f32 {
    time.rem_euclid(5) as f32 * 72.0
}

fn spins(on_ground: bool, held: bool) -> bool {
    !on_ground && !held
}

impl Spinning {
    /// Ends a server tick: a spider that no level's tick finds any more is forgotten.
    fn end_tick(&mut self) {
        let gone = self.seen.end_tick(self.spiders.keys().copied());
        self.spiders.retain(|spider, _| !gone.contains(spider));
    }
}

pub fn server_tick() {
    spinning().end_tick();
}

/// One tick of the spiders in `level`, after everything held there has been moved.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    if !spinning().christmas {
        return;
    }
    remember_held(&*host, level);
    // Its own statement: the lock must be free again before the game is asked anything.
    let list: Vec<(u128, bool)> = spinning().spiders.iter().map(|(&k, &v)| (k, v)).collect();
    for (spider, turned) in list {
        // Gone or in another level: not for this one to say.
        let Some(entity) = level.entity_by_uuid(&*host, EntityUuid(spider)) else {
            continue;
        };
        spinning().seen.see(spider);
        let turned = turn(host, level, spider, entity, turned);
        let mut spinning = spinning();
        match turned {
            Some(turned) => spinning.spiders.insert(spider, turned),
            None => spinning.spiders.remove(&spider),
        };
    }
}

fn remember_held(host: &dyn ServerHost, level: LevelRef) {
    let pairs = holding().pairs();
    for (_, thing) in pairs {
        let known = spinning().spiders.contains_key(&thing);
        if !known
            && level
                .entity_by_uuid(host, EntityUuid(thing))
                .is_some_and(|entity| is_one_of(host, entity, &SPIDERS))
        {
            spinning().spiders.insert(thing, false);
        }
    }
}

/// One tick of a spider that was held: whether it was turned, or None when it is gone.
/// Landing does not end it: it spins again the next time it is in the air.
fn turn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    spider: u128,
    entity: EntityRef,
    turned: bool,
) -> Option<bool> {
    if entity.is_alive(&*host) != Some(true) {
        return None;
    }
    let held = holding().is_held(spider);
    let spin = spins(entity.on_ground(&*host) != Some(false), held);
    if !spin && !turned {
        return Some(false);
    }
    let [yaw, pitch] = entity.rotation(&*host)?;
    // The players keep the last angle they were sent, so the real one is sent once at the end.
    // The head turns along: a client turns the body of a mob that falls straight after its head.
    let (yaw, head) = if spin {
        let angle = angle(level.game_time(&*host)?);
        (angle, angle)
    } else {
        (yaw, entity.head_yaw(&*host)?)
    };
    for player in level.online_players(&*host)? {
        // Refused for a player without a connection, who sees nothing anyway.
        entity.set_rotation_for(host, player, yaw, pitch, head);
    }
    Some(spin)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Midnight, UTC, at the start of 25 December.
    const CHRISTMAS_2023: u64 = 1_703_462_400;
    const CHRISTMAS_2024: u64 = 1_735_084_800;

    #[test]
    fn forgets_only_spiders_that_no_level_finds() {
        let mut spinning = Spinning {
            spiders: HashMap::from([(1, true), (2, false)]),
            ..Spinning::default()
        };
        for _ in 0..3 {
            spinning.seen.see(1);
            spinning.end_tick();
        }
        assert_eq!(spinning.spiders, HashMap::from([(1, true)]));
    }

    #[test]
    fn only_25_december_is_christmas() {
        // 2024 is a leap year, 2023 is not.
        for start in [CHRISTMAS_2023, CHRISTMAS_2024] {
            assert!(!is_christmas(start - SECONDS_A_DAY), "24 December");
            assert!(!is_christmas(start - 1), "the end of 24 December");
            assert!(is_christmas(start), "the start of 25 December");
            assert!(is_christmas(start + SECONDS_A_DAY - 1), "its end");
            assert!(!is_christmas(start + SECONDS_A_DAY), "26 December");
        }
    }

    #[test]
    fn christmas_comes_once_a_year() {
        // 2023 to 2026, from 1 January.
        let first = CHRISTMAS_2023 - 358 * SECONDS_A_DAY;
        let days = (0..365 * 4 + 1).filter(|day| is_christmas(first + day * SECONDS_A_DAY));
        assert_eq!(days.count(), 4);
    }

    #[test]
    fn turns_around_in_five_ticks() {
        let angles: Vec<f32> = (0..6).map(angle).collect();
        assert_eq!(angles, [0.0, 72.0, 144.0, 216.0, 288.0, 0.0]);
    }

    #[test]
    fn spins_only_in_the_air_and_let_go() {
        assert!(spins(false, false));
        assert!(!spins(true, false));
        assert!(!spins(false, true));
        assert!(!spins(true, true));
    }
}
