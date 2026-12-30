//! The item a cannon shoots (`EntityItemProjectile`): how it flies, what ends it, which items it
//! joins and how it looks until it lies on the ground.

/// Its width and height; the original places an item by its middle.
pub const SIZE: f64 = 0.25;
/// How far beside it another item may lie to be joined; no farther up or down.
pub const JOINS: f64 = 0.5;
/// The most items it looks at in one tick. The original has no bound.
pub const JOINS_AT_MOST: usize = 64;

/// The original keeps this number in the short form.
const GRAVITY: f64 = 0.04_f32 as f64;
/// What lava gives it upwards, and at most to each side.
const LAVA_PUSH: f64 = 0.2;
const DRAG: f64 = 0.98;
/// Blocks a tick, more than any cannon or fall gives it. The original has no bound.
const FASTEST: f64 = 32.0;
const BOUNCE: f64 = -0.5;

/// `EntityItem.lifespan`.
const LIFE: i32 = 6000;
const HEALTH: i16 = 5;
/// It burns for 15 seconds in lava, for 8 after fire.
const LAVA_FIRE: i16 = 300;
const FIRE_FIRE: i16 = 160;

/// What is saved of it beside its stack, under the names a lying item has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flight {
    pub age: i32,
    pub pickup_delay: i32,
    pub health: i16,
    /// The ticks it still burns.
    pub fire: i16,
}

impl Default for Flight {
    fn default() -> Self {
        Self {
            age: 0,
            pickup_delay: 0,
            health: HEALTH,
            fire: 0,
        }
    }
}

/// What its box touches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Touching {
    pub water: bool,
    pub fire: bool,
    pub lava: bool,
    /// Deep enough in lava to be hurt by the lava itself, not only by its heat.
    pub in_lava: bool,
}

impl Flight {
    /// Its fires and its delay, before it moves. False when it is burnt.
    pub fn before(&mut self, touching: Touching, fireproof: bool) -> bool {
        self.pickup_delay = match self.pickup_delay {
            left @ 1.. => left - 1,
            left => left,
        };
        if touching.water || fireproof {
            self.fire = 0;
        }
        if fireproof {
            return true;
        }
        if self.fire > 0 {
            if self.fire % 20 == 0 {
                self.hurt(1);
            }
            self.fire -= 1;
        }
        if touching.in_lava {
            self.hurt(4);
            self.fire = LAVA_FIRE;
        }
        if touching.lava || touching.fire {
            self.hurt(1);
            if !touching.water {
                self.fire = self.fire.max(FIRE_FIRE);
            }
        }
        self.health > 0
    }

    fn hurt(&mut self, by: i16) {
        self.health = self.health.saturating_sub(by);
    }

    /// One tick older. False when its time is over.
    pub fn ages(&mut self) -> bool {
        self.age = self.age.saturating_add(1);
        self.age < LIFE
    }

    /// What two joined items have: the longer delay and the longer life.
    pub fn joined(self, delay: i32, age: i32) -> (i32, i32) {
        (self.pickup_delay.max(delay), self.age.min(age))
    }
}

/// Whether lava at its feet hurts it. The original looks for it in a box turned inside out, which
/// is there only while the feet are in this part of their cell.
pub fn sinks(feet: f64) -> bool {
    (0.15..0.6).contains(&(feet - feet.floor()))
}

/// The speed it moves with in this tick. It is never slowed in the air.
pub fn falls([x, y, z]: [f64; 3]) -> [f64; 3] {
    // Only a command gives it more than the limit, or no number at all.
    [x, y - GRAVITY, z].map(|v| {
        if v.is_finite() {
            v.clamp(-FASTEST, FASTEST)
        } else {
            0.0
        }
    })
}

/// The speed left after a move that was to go `asked` and went `moved`, and whether it stands on
/// the ground now.
pub fn stopped(asked: [f64; 3], moved: [f64; 3]) -> ([f64; 3], bool) {
    let hit: [bool; 3] = std::array::from_fn(|i| (asked[i] - moved[i]).abs() > 1.0e-5);
    let left = std::array::from_fn(|i| if hit[i] { 0.0 } else { asked[i] });
    (left, hit[1] && asked[1] < 0.0)
}

/// What the ground leaves of its speed, once: the lying item goes on with it.
pub fn lands([x, y, z]: [f64; 3], slipperiness: f64) -> [f64; 3] {
    let across = slipperiness * DRAG;
    [x * across, y * BOUNCE, z * across]
}

/// The speed lava throws it up with. `chance` are four random numbers from 0 to 1.
pub fn thrown(chance: [f32; 4]) -> [f64; 3] {
    let [a, b, c, d] = chance.map(f64::from);
    [(a - b) * LAVA_PUSH, LAVA_PUSH, (c - d) * LAVA_PUSH]
}

/// Whether it looks around in this tick, its `lived`th: in a new cell, or every 25 ticks.
/// `from` and `to` are its middle.
pub fn looks_around(from: [f64; 3], to: [f64; 3], lived: i32) -> bool {
    let cut = |at: [f64; 3]| at.map(|v| v as i32);
    cut(from) != cut(to) || lived % 25 == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joining {
    /// It goes into the other one.
    IntoOther,
    /// The other one goes into it.
    IntoThis,
}

/// `EntityItem.combineItems` for two stacks of the same item: the smaller one goes.
pub fn joins(this: u32, other: u32, most: u32) -> Option<Joining> {
    if this.saturating_add(other) > most {
        None
    } else if other < this {
        Some(Joining::IntoThis)
    } else {
        Some(Joining::IntoOther)
    }
}

/// How many of its item a stack of `count` shows, as a lying one does, and where each is.
pub fn copies(count: u32) -> &'static [[f32; 3]] {
    const AT: [[f32; 3]; 5] = [
        [0.0; 3],
        [0.08, 0.05, -0.06],
        [-0.07, 0.03, 0.08],
        [0.05, 0.1, 0.07],
        [-0.08, 0.08, -0.05],
    ];
    let shown = match count {
        0 | 1 => 1,
        2..=16 => 2,
        17..=32 => 3,
        33..=48 => 4,
        _ => 5,
    };
    &AT[..shown]
}

/// How high the item floats over its feet and how far it has turned, in radians, `age` ticks old.
pub fn floats(age: i32) -> (f32, f32) {
    // An item's model reaches this far under its middle, and a lying one is held a little higher.
    const MIDDLE: f32 = 0.125 + 0.0625;
    let age = age as f32;
    ((age / 10.0).sin() * 0.1 + 0.1 + MIDDLE, age / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ticks a fall from `height` takes.
    fn ticks_down(height: f64) -> i32 {
        let (mut speed, mut left, mut ticks) = ([0.0; 3], height, 0);
        while left > 0.0 {
            speed = falls(speed);
            left += speed[1];
            ticks += 1;
        }
        ticks
    }

    #[test]
    fn falls_ten_blocks_in_twenty_two_ticks() {
        assert_eq!(ticks_down(10.0), 22);
        assert_eq!(falls([f64::NAN, 1.0e9, -1.0e9]), [0.0, FASTEST, -FASTEST]);
    }

    #[test]
    fn keeps_its_way_in_the_air_and_loses_it_on_the_ground() {
        let asked = [1.0, -0.5, 0.25];
        assert_eq!(stopped(asked, asked), (asked, false));
        let (left, ground) = stopped(asked, [1.0, -0.2, 0.25]);
        assert_eq!((left, ground), ([1.0, 0.0, 0.25], true));
        let [x, _, z] = lands(left, 0.6);
        assert!((x - 0.588).abs() < 1.0e-9 && (z - 0.147).abs() < 1.0e-9);
        // A ceiling is no ground.
        assert!(!stopped([0.0, 0.5, 0.0], [0.0, 0.1, 0.0]).1);
    }

    #[test]
    fn lava_throws_it_up_and_a_little_aside() {
        assert_eq!(thrown([0.5; 4]), [0.0, 0.2, 0.0]);
        let [x, y, z] = thrown([1.0, 0.0, 0.0, 1.0]);
        assert_eq!([x, y, z], [0.2, 0.2, -0.2]);
    }

    #[test]
    fn burns_away_in_lava_unless_it_is_fireproof() {
        let deep = Touching {
            lava: true,
            in_lava: true,
            ..Touching::default()
        };
        let mut flight = Flight::default();
        assert!(!flight.before(deep, false));
        let mut flight = Flight::default();
        for _ in 0..1000 {
            assert!(flight.before(deep, true));
        }
        assert_eq!((flight.health, flight.fire), (HEALTH, 0));
        // Dancing on it, the third touch in a row is the last: heat and its own fire hurt it.
        let touching = Touching {
            lava: true,
            ..Touching::default()
        };
        let mut flight = Flight::default();
        let lasts = (0..100).take_while(|_| flight.before(touching, false));
        assert_eq!(lasts.count(), 2);
        assert!(sinks(3.2) && sinks(-3.7) && !sinks(3.8) && !sinks(3.0));
    }

    #[test]
    fn water_puts_it_out() {
        let mut flight = Flight {
            fire: 200,
            ..Flight::default()
        };
        let wet = Touching {
            water: true,
            ..Touching::default()
        };
        assert!(flight.before(wet, false));
        assert_eq!((flight.health, flight.fire), (HEALTH, 0));
    }

    #[test]
    fn counts_its_delay_down_and_its_age_up() {
        let mut flight = Flight {
            pickup_delay: 2,
            ..Flight::default()
        };
        for left in [1, 0, 0] {
            assert!(flight.before(Touching::default(), false) && flight.ages());
            assert_eq!(flight.pickup_delay, left);
        }
        flight.age = LIFE - 2;
        assert!(flight.ages());
        assert!(!flight.ages());
        flight.age = i32::MAX;
        assert!(!flight.ages());
    }

    #[test]
    fn the_smaller_stack_goes_into_the_larger() {
        assert_eq!(joins(1, 1, 64), Some(Joining::IntoOther));
        assert_eq!(joins(1, 5, 64), Some(Joining::IntoOther));
        assert_eq!(joins(5, 1, 64), Some(Joining::IntoThis));
        assert_eq!(joins(60, 5, 64), None);
        assert_eq!(joins(u32::MAX, 5, 64), None);
        let flight = Flight {
            pickup_delay: 20,
            age: 3,
            ..Flight::default()
        };
        assert_eq!(flight.joined(10, 100), (20, 3));
    }

    #[test]
    fn looks_around_in_a_new_cell_and_every_25_ticks() {
        let here = [0.5, 4.5, 0.5];
        assert!(!looks_around(here, [0.9, 4.1, 0.5], 24));
        assert!(looks_around(here, here, 25));
        assert!(looks_around(here, [0.5, 3.9, 0.5], 1));
    }

    #[test]
    fn shows_more_of_a_larger_stack() {
        let shown = [1, 2, 16, 17, 33, 64].map(|count| copies(count).len());
        assert_eq!(shown, [1, 2, 2, 3, 4, 5]);
    }
}
