use crate::cannon::Fall;
use crate::{length, unit, Sound, V3};
use rekkit_core::util::XorShift64;

pub const DURABILITY: u32 = 50;
pub const LIGHTNING_DAMAGE: u32 = 5;
pub const BURN_TICKS: u32 = 160;

const LAVA_BURN_TICKS: u32 = 300;
const LAVA_DAMAGE: u32 = 4;

#[derive(Debug, PartialEq)]
pub enum Cause<'a> {
    Nobody,

    Someone,

    Shot(&'a mut V3),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Hit {
    pub sound: Option<Sound>,

    pub leather: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dummy {
    pub durability: u32,

    pub rock_sum: u32,

    pub rock_ticks: u32,
    pub rock_side: i32,
    pub fall: Fall,
    pub burning: u32,
}

impl Default for Dummy {
    fn default() -> Self {
        Self {
            durability: DURABILITY,
            rock_sum: 0,
            rock_ticks: 0,
            rock_side: 1,
            fall: Fall::default(),
            burning: 0,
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

    pub fn burn(&mut self, contact: u32, in_water: bool) -> u32 {
        if in_water {
            self.burning = 0;
        } else if contact >= LAVA_DAMAGE {
            self.burning = LAVA_BURN_TICKS;
        } else if contact > 0 {
            self.burning = self.burning.max(BURN_TICKS);
        }
        if contact > 0 || self.burning == 0 {
            return contact;
        }
        let hurts = self.burning.is_multiple_of(20);
        self.burning -= 1;
        u32::from(hurts)
    }

    pub fn motion(&mut self, vel: V3, on_ground: bool) -> V3 {
        if on_ground {
            return [0.0; 3];
        }
        let down = vel[1] - 0.05;
        self.fall.distance -= down;
        [0.0, down, 0.0]
    }
}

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
