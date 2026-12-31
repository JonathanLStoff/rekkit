//! The item cannon (`TileEntityCannon`): where it is told to aim, how it turns there, and how it
//! shoots.

use std::collections::HashMap;
use std::hash::Hash;

/// It shoots at every full twenty ticks of the world's time.
pub const PERIOD: i64 = 20;
pub const PICKUP_DELAY: i32 = 20;
/// The most it shoots with, for the server's sake: enough for a target some 430 blocks away. The
/// original knows no limit.
const FASTEST: f64 = 6.0;

const PITCH: f64 = 45.0;
const SPEED: f64 = 1.4;
/// Pitch and speed go this part of the way in a tick.
const EASE: f64 = 20.0;
const TURN: f64 = 3.0;

/// How the item is thrown: degrees, and blocks a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub pitch: f64,
    pub yaw: f64,
    pub speed: f64,
}

impl Aim {
    /// How a new cannon, and one that was just loaded, stands.
    pub const NEW: Self = Self {
        pitch: PITCH,
        yaw: 0.0,
        speed: SPEED,
    };
    /// What a new cannon is told: it stands steep and sinks to level.
    pub const TOLD: Self = Self {
        pitch: 0.0,
        ..Self::NEW
    };

    /// What was saved, with a new cannon's numbers for what is missing or none.
    pub fn read(pitch: Option<f64>, yaw: Option<f64>, speed: Option<f64>) -> Self {
        let number = |value: Option<f64>, or: f64| value.filter(|v| !v.is_nan()).unwrap_or(or);
        // The original goes back to the steep start from a pitch that is no number.
        let odd = pitch.is_some_and(f64::is_nan);
        Self {
            pitch: number(pitch, if odd { PITCH } else { Self::TOLD.pitch }).clamp(-90.0, 90.0),
            yaw: number(yaw, 0.0).clamp(-360.0, 360.0),
            speed: number(speed, SPEED).clamp(0.0, FASTEST),
        }
    }

    /// `setTarget`: how to hit the top of the block at `target` from the cannon at `from`, in an
    /// arc that is higher for a farther or higher one.
    pub fn at(from: [i32; 3], target: [i32; 3]) -> Self {
        let [x, y, z]: [f64; 3] =
            std::array::from_fn(|i| f64::from(target[i]) - f64::from(from[i]));
        let up = y + 1.0;
        let across = x.hypot(z);
        let lob = (5.0 + across + (up * 4.0).max(0.0)).clamp(20.0, 75.0);
        // The arc in twentieths of a tick, as `calculateTrajectory` reckons it.
        let steps = f64::from(lob as f32) * 20.0;
        let fallen = 1.0e-4 * (0.5 * steps * steps + steps);
        let [vx, vy, vz] = [x, up + fallen, z].map(|way| way * 20.0 / steps);
        let speed = (vx * vx + vy * vy + vz * vz).sqrt();
        Self::read(
            Some((vy / speed).asin().to_degrees()),
            Some(vz.atan2(vx).to_degrees() - 90.0),
            Some(speed),
        )
    }

    /// One tick nearer to what it is `told`.
    pub fn follow(&mut self, told: Self) {
        self.pitch -= (self.pitch - told.pitch) / EASE;
        self.speed -= (self.speed - told.speed) / EASE;
        self.yaw = half_turn(self.yaw);
        let yaw = half_turn(told.yaw);
        let left = yaw - self.yaw;
        if left.abs() < TURN {
            self.yaw = yaw;
        } else if left.abs() > 180.0 {
            // The other way round is shorter.
            self.yaw -= TURN.copysign(left);
        } else {
            self.yaw += TURN.copysign(left);
        }
    }

    /// The speed of what it shoots now.
    pub fn motion(self) -> [f64; 3] {
        let pitch = self.pitch.to_radians();
        let yaw = (180.0 - self.yaw).to_radians();
        let across = pitch.cos() * self.speed;
        [
            -across * yaw.sin(),
            pitch.sin() * self.speed,
            -across * yaw.cos(),
        ]
    }

    /// Where its `n`th puff of smoke rises, from the block's low corner: scattered evenly, for a
    /// client has no random numbers to give.
    pub fn smoke(self, n: i64) -> [f64; 3] {
        let n = (n % 10_000) as f64;
        let [a, b] = [0.754_877_666, 0.569_840_291].map(|step| (n * step).fract().abs());
        let angle = (self.yaw - 90.0).to_radians();
        [
            -0.5 * angle.cos() + 0.3 + a * 0.4,
            0.7,
            -0.5 * angle.sin() + 0.3 + b * 0.4,
        ]
    }
}

fn half_turn(angle: f64) -> f64 {
    let angle = angle % 360.0;
    if angle > 180.0 {
        angle - 360.0
    } else if angle < -180.0 {
        angle + 360.0
    } else {
        angle
    }
}

/// How the cannons of one side stand now, by their place. As the original's, not saved: a loaded
/// one starts steep again and turns to its target.
#[derive(Debug)]
pub struct Cannons<K>(HashMap<K, Standing>);

#[derive(Clone, Copy, Debug)]
pub struct Standing {
    pub aim: Aim,
    /// The time of the last shot it was told of.
    fired: Option<i64>,
    /// The ticks since it shot, counted by a client.
    pub since_fired: i32,
    ticked: i64,
}

/// A cannon that did not tick for so long is gone.
const FORGOTTEN: u64 = 200;
/// A shot older than this was before the client saw the cannon.
const FRESH: i64 = 20;
const LONG_AGO: i32 = 100;

impl<K> Default for Cannons<K> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<K: Clone + Eq + Hash> Cannons<K> {
    /// A tick, at the time `now`, of the cannon at `place`, which is `told` to aim.
    pub fn tick(&mut self, place: &K, told: Aim, now: i64) -> Aim {
        let standing = self.standing(place, now);
        standing.aim.follow(told);
        standing.aim
    }

    /// Counts the ticks since the shot at the time `fired`. True when it is a new one.
    pub fn hears(&mut self, place: &K, fired: Option<i64>, now: i64) -> bool {
        let standing = self.standing(place, now);
        let new = fired.is_some_and(|at| standing.fired != Some(at) && (now - at).abs() < FRESH);
        standing.fired = fired;
        if new {
            standing.since_fired = 0;
        } else {
            standing.since_fired = (standing.since_fired + 1).min(LONG_AGO);
        }
        new
    }

    /// It has a target now and looks there at once; only its speed still changes slowly.
    pub fn turn(&mut self, place: &K, told: Aim, now: i64) {
        let aim = &mut self.standing(place, now).aim;
        (aim.pitch, aim.yaw) = (told.pitch, told.yaw);
    }

    pub fn forget(&mut self, place: &K) {
        self.0.remove(place);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// How the cannon at `place` stands; one that did not tick yet stands like a new one.
    pub fn at(&self, place: &K) -> Standing {
        self.0.get(place).copied().unwrap_or(Standing::new(0))
    }

    fn standing(&mut self, place: &K, now: i64) -> &mut Standing {
        // The time can also go back, in another world.
        let ticks = |standing: &Standing| (now - standing.ticked).unsigned_abs() < FORGOTTEN;
        if !self.0.get(place).is_some_and(ticks) {
            self.0.retain(|_, standing| ticks(standing));
        }
        let standing = self.0.entry(place.clone()).or_insert(Standing::new(now));
        standing.ticked = now;
        standing
    }
}

impl Standing {
    const fn new(now: i64) -> Self {
        Self {
            aim: Aim::NEW,
            fired: None,
            since_fired: LONG_AGO,
            ticked: now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::projectile::falls;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1.0e-6
    }

    #[test]
    fn a_new_cannon_sinks_to_level() {
        let mut aim = Aim::NEW;
        aim.follow(Aim::TOLD);
        assert!(near(aim.pitch, 42.75) && near(aim.yaw, 0.0) && near(aim.speed, 1.4));
        for _ in 0..200 {
            aim.follow(Aim::TOLD);
        }
        assert!(aim.pitch < 0.01);
    }

    #[test]
    fn turns_three_degrees_a_tick_the_short_way() {
        let told = |yaw| Aim { yaw, ..Aim::TOLD };
        let mut aim = Aim::NEW;
        aim.follow(told(90.0));
        assert!(near(aim.yaw, 3.0));
        aim.follow(told(5.0));
        assert!(near(aim.yaw, 5.0));
        let mut aim = Aim {
            yaw: 170.0,
            ..Aim::NEW
        };
        aim.follow(told(-170.0));
        assert!(near(aim.yaw, 173.0), "{aim:?}");
        for _ in 0..10 {
            aim.follow(told(-170.0));
        }
        assert!(near(aim.yaw, -170.0), "{aim:?}");
        // -270 is a quarter to the other side.
        let mut aim = Aim::NEW;
        aim.follow(told(-270.0));
        assert!(near(aim.yaw, 3.0));
    }

    #[test]
    fn shoots_south_at_yaw_0() {
        let level = Aim {
            pitch: 0.0,
            ..Aim::NEW
        };
        let [x, y, z] = level.motion();
        assert!(near(x, 0.0) && near(y, 0.0) && near(z, 1.4));
        let [x, _, z] = Aim { yaw: 90.0, ..level }.motion();
        assert!(near(x, -1.4) && near(z, 0.0));
        let [_, y, z] = Aim::NEW.motion();
        assert!(near(y, z) && y > 0.98);
    }

    /// Where a shot falls through the height of its target's top.
    fn comes_down(from: [i32; 3], target: [i32; 3]) -> [f64; 3] {
        let mut speed = Aim::at(from, target).motion();
        let mut at = from.map(f64::from);
        loop {
            speed = falls(speed);
            let next: [f64; 3] = std::array::from_fn(|i| at[i] + speed[i]);
            let top = f64::from(target[1]) + 1.0;
            if speed[1] < 0.0 && next[1] < top {
                let part = (at[1] - top) / (at[1] - next[1]);
                return std::array::from_fn(|i| at[i] + part * speed[i]);
            }
            at = next;
        }
    }

    /// `calculateTrajectory` reckons a fall of 0.02 s^2 + 0.002 s in s ticks, but an item falls
    /// 0.02 s^2 + 0.02 s. So every shot of the original comes down about a tick too early, and that
    /// much short of its target.
    #[test]
    fn a_shot_comes_down_on_its_target() {
        let from = [10, 64, -5];
        for (target, short) in [
            ([10, 64, 3], 0.42),
            ([-40, 60, 20], 0.79),
            ([30, 90, -5], 0.32),
            ([10, 64, -45], 0.75),
            ([90, 64, -5], 0.97),
            ([10, 64, 395], 4.85),
            ([-250, 80, -205], 4.65),
        ] {
            let at = comes_down(from, target);
            let far = |to: [f64; 3]| (to[0] - f64::from(from[0])).hypot(to[2] - f64::from(from[2]));
            let whole = target.map(f64::from);
            let left = far(whole) - far(at);
            assert!(
                (left - short).abs() < 0.01,
                "{target:?}: {at:?}, {left} short"
            );
            // And it flies straight there.
            let beside = (at[0] - whole[0]).hypot(at[2] - whole[2]) - left;
            assert!(near(beside, 0.0), "{target:?}: {at:?}");
        }
    }

    #[test]
    fn aims_at_any_distance_and_never_shoots_faster_than_it_may() {
        assert!(Aim::at([0; 3], [0, 0, 430]).speed < FASTEST);
        for far in [[0, 0, 500], [i32::MAX, i32::MIN, 0]] {
            let aim = Aim::at([0; 3], far);
            assert_eq!(aim.speed, FASTEST);
            assert!(aim.pitch.is_finite() && aim.yaw.is_finite());
        }
        let below = Aim::at([0, 128, 0], [0, 0, 0]);
        assert!(
            below.speed <= FASTEST && near(below.pitch, -90.0),
            "{below:?}"
        );
        // The cannon's own block: straight up.
        let own = Aim::at([0; 3], [0; 3]);
        assert!(near(own.pitch, 90.0) && own.speed.is_finite());
    }

    #[test]
    fn odd_numbers_are_a_new_cannons() {
        assert_eq!(Aim::read(None, None, None), Aim::TOLD);
        let odd = Some(f64::NAN);
        assert_eq!(Aim::read(odd, odd, odd), Aim::NEW);
        let much = Some(f64::INFINITY);
        let most = Aim::read(much, much, much);
        assert_eq!([most.pitch, most.yaw, most.speed], [90.0, 360.0, 6.0]);
    }

    #[test]
    fn a_shot_is_heard_once() {
        let mut cannons = Cannons::default();
        // It shot long before it was seen.
        assert!(!cannons.hears(&1, Some(40), 1000));
        assert_eq!(cannons.at(&1).since_fired, 100);
        assert!(cannons.hears(&1, Some(1000), 1001));
        assert_eq!(cannons.at(&1).since_fired, 0);
        assert!(!cannons.hears(&1, Some(1000), 1002));
        assert_eq!(cannons.at(&1).since_fired, 1);
        assert!(cannons.hears(&1, Some(1020), 1020));
    }

    #[test]
    fn a_loaded_cannon_stands_like_a_new_one() {
        let mut cannons = Cannons::default();
        let told = Aim::at([0; 3], [8, 0, 0]);
        cannons.turn(&1, told, 5);
        assert_eq!(cannons.at(&1).aim.yaw, told.yaw);
        assert_eq!(cannons.at(&1).aim.speed, 1.4);
        cannons.forget(&1);
        assert_eq!(cannons.at(&1).aim, Aim::NEW);
        cannons.tick(&1, told, 5);
        cannons.tick(&2, told, 500);
        assert_eq!(cannons.0.len(), 1);
    }

    #[test]
    fn smokes_before_its_mouth() {
        // It looks south, and the smoke is there.
        for n in [0, 1, 7, -3, i64::MAX] {
            let [x, y, z] = Aim::NEW.smoke(n);
            assert!((0.29..0.71).contains(&x) && near(y, 0.7) && (0.79..1.21).contains(&z));
        }
    }
}
