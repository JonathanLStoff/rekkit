use crate::draw::{draw, LEAST_DRAW};
use crate::flight::Kind;
use crate::{own_name, Sound, BOW, CLICK, EXPLODE, THUNDER};
use rekkit_core::util::XorShift64;

pub const HOLD_TICKS: u32 = 72000;
pub const MUZZLE_ANGLE: f64 = 23.0;

const HELD_CODE: u32 = 100;
const READY_CODE: u32 = 101;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gun {
    Musket,
    Bayonet,
    Blunderbuss,
    Crossbow,
    Blowgun,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kick {
    pub back: f64,
    pub up: f64,
}

impl Gun {
    pub fn of(id: &str) -> Option<Self> {
        match own_name(id)? {
            "musket" => Some(Self::Musket),
            "musket_bayonet" => Some(Self::Bayonet),
            "blunderbuss" => Some(Self::Blunderbuss),
            "crossbow" => Some(Self::Crossbow),
            "blowgun" => Some(Self::Blowgun),
            _ => None,
        }
    }

    pub fn ammo(self) -> &'static str {
        match self {
            Self::Musket | Self::Bayonet => "ferris_weaponry:musket_round",
            Self::Blunderbuss => "ferris_weaponry:blunderbuss_shot",
            Self::Crossbow => "ferris_weaponry:crossbow_bolt",
            Self::Blowgun => "ferris_weaponry:poisonous_dart",
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Self::Musket | Self::Bayonet => Kind::Bullet,
            Self::Blunderbuss => Kind::Pellet,
            Self::Crossbow => Kind::Bolt,
            Self::Blowgun => Kind::Dart,
        }
    }

    pub fn projectiles(self) -> u32 {
        if self == Self::Blunderbuss {
            10
        } else {
            1
        }
    }

    pub fn steps(self) -> u32 {
        match self {
            Self::Musket | Self::Bayonet => 2,
            _ => 1,
        }
    }

    pub fn step_ticks(self) -> u32 {
        if self == Self::Blowgun {
            10
        } else {
            20
        }
    }

    pub fn shot_wear(self) -> u32 {
        match self {
            Self::Musket | Self::Bayonet | Self::Blunderbuss => 4,
            Self::Crossbow | Self::Blowgun => 0,
        }
    }

    pub fn kick(self, sneaking: bool) -> Kick {
        let (back, up) = match (self, sneaking) {
            (Self::Musket | Self::Bayonet, false) => (0.1, 15.0),
            (Self::Musket | Self::Bayonet, true) => (0.05, 7.5),
            (Self::Blunderbuss, false) => (0.2, 25.0),
            (Self::Blunderbuss, true) => (0.1, 17.5),
            (Self::Crossbow, false) => (0.0, 8.0),
            (Self::Crossbow, true) => (0.0, 4.0),
            (Self::Blowgun, _) => (0.0, 0.0),
        };
        Kick { back, up }
    }

    pub fn shot_sounds(self, rng: &mut XorShift64) -> Vec<Sound> {
        match self {
            Self::Musket | Self::Bayonet => vec![
                Sound::new(EXPLODE, 3.0, 1.0 / (rng.unit() * 0.4 + 0.7)),
                Sound::new(THUNDER, 3.0, 1.0 / (rng.unit() * 0.4 + 0.4)),
            ],
            Self::Blunderbuss => {
                vec![Sound::new(EXPLODE, 3.0, 1.0 / (rng.unit() * 0.4 + 1.0))]
            }
            Self::Crossbow => vec![Sound::new(BOW, 1.0, 1.0 / (rng.unit() * 0.4 + 0.8))],
            Self::Blowgun => vec![puff(rng)],
        }
    }

    pub fn empty_sound(self, rng: &mut XorShift64) -> Sound {
        if self == Self::Blowgun {
            puff(rng)
        } else {
            Sound::new(CLICK, 1.0, 1.25)
        }
    }

    fn step_sound(self, done: u32, rng: &mut XorShift64) -> Option<Sound> {
        (self.steps() == 2 && done == 1).then(|| {
            Sound::new(
                "minecraft:block.note_block.hat",
                2.0,
                rng.unit() * 0.4 + 0.4,
            )
        })
    }

    fn loaded_sound(self, rng: &mut XorShift64) -> Sound {
        match self {
            Self::Musket | Self::Bayonet => Sound::new(CLICK, 1.0, 1.0 / (rng.unit() * 0.4 + 0.8)),
            Self::Blunderbuss => Sound::new("minecraft:block.wooden_door.close", 0.8, 2.0),
            Self::Crossbow | Self::Blowgun => {
                Sound::new(CLICK, 0.8, 1.0 / (rng.unit() * 0.4 + 0.4))
            }
        }
    }

    fn aim_sound(self, rng: &mut XorShift64) -> Option<Sound> {
        (self == Self::Blowgun).then(|| {
            Sound::new(
                "minecraft:entity.player.breath",
                1.0,
                1.0 / (rng.unit() * 0.4 + 0.8),
            )
        })
    }
}

fn puff(rng: &mut XorShift64) -> Sound {
    Sound::new(BOW, 1.0, 1.0 / (rng.unit() * 0.2 + 0.5))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    Empty(Sound),
    Step { ticks: u32, sound: Option<Sound> },
    Loaded(Sound),
    Aim(Option<Sound>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reload {
    Steps(u32),
    Held,
    Ready,
}

impl Default for Reload {
    fn default() -> Self {
        Self::Steps(0)
    }
}

impl Reload {
    pub fn press(&mut self, gun: Gun, has_ammo: bool, rng: &mut XorShift64) -> Press {
        match *self {
            Self::Held | Self::Ready => {
                *self = Self::Ready;
                Press::Aim(gun.aim_sound(rng))
            }
            Self::Steps(_) if !has_ammo => {
                *self = Self::default();
                Press::Empty(gun.empty_sound(rng))
            }
            Self::Steps(done) if done >= gun.steps() => {
                *self = Self::Held;
                Press::Loaded(gun.loaded_sound(rng))
            }
            Self::Steps(done) => Press::Step {
                ticks: gun.step_ticks(),
                sound: gun.step_sound(done, rng),
            },
        }
    }

    pub fn step_over(&mut self, gun: Gun) {
        if let Self::Steps(done) = self {
            *done = (*done + 1).min(gun.steps());
        }
    }

    pub fn release(&mut self, gun: Gun, held: u32, has_ammo: bool) -> Option<f64> {
        match *self {
            Self::Steps(_) => {
                *self = Self::default();
                None
            }
            Self::Held => {
                *self = Self::Ready;
                None
            }
            Self::Ready => {
                let draw = draw(held);
                if gun == Gun::Blowgun && draw < LEAST_DRAW {
                    return None;
                }
                *self = Self::default();
                has_ammo.then_some(draw)
            }
        }
    }

    pub fn put_away(&mut self) {
        if *self == Self::Held {
            *self = Self::Ready;
        }
    }

    pub fn is_loaded(self) -> bool {
        matches!(self, Self::Held | Self::Ready)
    }

    pub fn blocks_attacks(self) -> bool {
        self != Self::Ready
    }

    pub fn code(self) -> u32 {
        match self {
            Self::Steps(done) => done,
            Self::Held => HELD_CODE,
            Self::Ready => READY_CODE,
        }
    }

    pub fn from_code(gun: Gun, code: u32) -> Self {
        match code {
            HELD_CODE => Self::Held,
            READY_CODE => Self::Ready,
            done if done <= gun.steps() => Self::Steps(done),
            _ => Self::default(),
        }
    }
}
