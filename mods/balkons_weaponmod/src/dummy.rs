//! The training dummy: wear, rocking and falling.

use crate::cannon::Fall;
use crate::{length, unit, Sound, V3};
use rekkit_core::util::XorShift64;

pub const DURABILITY: u32 = 50;

/// What hit it.
#[derive(Debug, PartialEq)]
pub enum Cause<'a> {
    /// A fall, fire, a blast nobody made: the only ones that wear it.
    Nobody,
    /// A creature, a player or a projectile that is not this mod's.
    Someone,
    /// One of this mod's projectiles, by its motion.
    Shot(&'a mut V3),
}

/// What came of a hit. It always answers "not hurt", so this mod's projectiles bounce off.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Hit {
    pub sound: Option<Sound>,
    /// It broke and leaves this much leather, maybe none.
    pub leather: Option<u32>,
}

/// To save: `durability`.
#[derive(Debug, Clone, PartialEq)]
pub struct Dummy {
    pub durability: u32,
    /// 5 for each point of damage, at most 50, falling by 1 a tick.
    pub rock_sum: u32,
    /// Ticks left of the 10 it rocks after a hit, to `rock_side` (1 or -1).
    pub rock_ticks: u32,
    pub rock_side: i32,
    pub fall: Fall,
}

impl Default for Dummy {
    fn default() -> Self {
        Self {
            durability: DURABILITY,
            rock_sum: 0,
            rock_ticks: 0,
            rock_side: 1,
            fall: Fall::default(),
        }
    }
}

impl Dummy {
    pub fn tick(&mut self) {
        self.rock_ticks = self.rock_ticks.saturating_sub(1);
        self.rock_sum = self.rock_sum.saturating_sub(1);
    }

    pub fn hit(&mut self, amount: u32, cause: Cause, rng: &mut XorShift64) -> Hit {
        if amount == 0 {
            return Hit::default();
        }
        self.rock_side = -self.rock_side;
        self.rock_ticks = 10;
        self.rock_sum = self
            .rock_sum
            .saturating_add(amount.saturating_mul(5))
            .min(50);
        let mut hit = Hit::default();
        match cause {
            Cause::Nobody => {
                self.durability = self.durability.saturating_sub(amount);
                hit.leather = (self.durability == 0).then(|| leather(rng));
            }
            Cause::Someone => hit.sound = Some(sound(rng)),
            Cause::Shot(vel) if length(*vel) > 0.5 => {
                *vel = vel.map(|axis| axis * 0.1);
                hit.sound = Some(sound(rng));
            }
            Cause::Shot(vel) => *vel = vel.map(|_| unit(rng) - 0.5),
        }
        hit
    }

    /// The motion for this tick, straight down; `on_ground` is how the last move ended. A landing
    /// ([`Fall::moved`]) is a hit by [`Cause::Nobody`] of one for each whole block.
    pub fn motion(&mut self, vel: V3, on_ground: bool) -> V3 {
        if on_ground {
            return [0.0; 3];
        }
        let down = vel[1] - 0.05;
        self.fall.distance -= down;
        [0.0, down, 0.0]
    }
}

/// 0 to 7, each piece less likely than the one before.
fn leather(rng: &mut XorShift64) -> u32 {
    let mut count = 0;
    while u64::from(count) < rng.next_u64() % 8 {
        count += 1;
    }
    count
}

fn sound(rng: &mut XorShift64) -> Sound {
    let (event, base) = if rng.one_in(2) {
        ("minecraft:block.wool.step", 0.4)
    } else {
        ("minecraft:block.wood.step", 0.2)
    };
    Sound {
        event,
        volume: 0.7,
        pitch: (0.2 / unit(rng) + base).min(2.0),
    }
}
