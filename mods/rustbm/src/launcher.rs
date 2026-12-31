use serde::{Deserialize, Serialize};

use crate::explosive::Facing;
use crate::frequency::{Frequency, Listeners, Pos};
use crate::missile::{Item, Missile, Payload};

pub const MAX_DISTANCE: f64 = 10000.0;

pub const PLATFORM_MIN: f64 = 10.0;

pub const CRUISE_MIN: f64 = 8.0;

pub const CRUISE_MAX_TIER: u8 = 3;

pub const CRUISE_JOULES: f64 = 800000.0;

pub const NO_FRAME: f64 = 30.0;

pub const LOCK_MIN: i32 = 3;
pub const LOCK_MAX: i32 = 99;

pub const EASE: f64 = 0.1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    One,
    Two,
    Three,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Store {
    pub max_joules: f64,
    pub volts: f64,
}

impl Tier {
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::One),
            1 => Some(Self::Two),
            2 => Some(Self::Three),
            _ => None,
        }
    }

    #[must_use]
    pub fn index(self) -> u8 {
        self as u8
    }

    #[must_use]
    pub fn far_limit(self) -> f64 {
        match self {
            Self::One => MAX_DISTANCE / 10.0,
            Self::Two => MAX_DISTANCE / 5.0,
            Self::Three => MAX_DISTANCE,
        }
    }

    #[must_use]
    pub fn inaccuracy(self) -> f64 {
        match self {
            Self::One => 15.0,
            Self::Two => 7.0,
            Self::Three => 0.0,
        }
    }

    #[must_use]
    pub fn store(self) -> Store {
        match self {
            Self::One => Store {
                max_joules: 400000.0,
                volts: 120.0,
            },
            Self::Two => Store {
                max_joules: 60000.0,
                volts: 240.0,
            },
            Self::Three => Store {
                max_joules: 800000.0,
                volts: 480.0,
            },
        }
    }
}

#[must_use]
pub fn platform_cells(base: Pos, facing: Facing) -> [Pos; 7] {
    let (dx, dz) = if matches!(facing, Facing::North | Facing::South) {
        (1, 0)
    } else {
        (0, 1)
    };
    let [x, y, z] = base;
    let mut cells = [base; 7];
    for (i, (side, dy)) in [(1, 0), (1, 1), (1, 2), (-1, 0), (-1, 1), (-1, 2)]
        .into_iter()
        .enumerate()
    {
        cells[i + 1] = [x + side * dx, y + dy, z + side * dz];
    }
    cells
}

#[must_use]
pub const fn frame_cells(base: Pos) -> [Pos; 2] {
    let [x, y, z] = base;
    [[x, y + 1, z], [x, y + 2, z]]
}

#[must_use]
pub fn platform_spawn(base: Pos) -> [f64; 3] {
    [
        f64::from(base[0]) + 0.5,
        f64::from(base[1]) + 2.0,
        f64::from(base[2]) + 0.5,
    ]
}

#[must_use]
pub fn cruise_spawn(at: Pos) -> [f64; 3] {
    [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]) + 0.2,
        f64::from(at[2]) + 0.5,
    ]
}

fn ground_distance(base: Pos, target: [f64; 3]) -> f64 {
    (target[0] - f64::from(base[0])).hypot(target[2] - f64::from(base[2]))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Fine,
    TooClose,
    TooFar,
}

#[must_use]
pub fn platform_reach(tier: Tier, base: Pos, target: [f64; 3]) -> Reach {
    let d = ground_distance(base, target);
    if d < PLATFORM_MIN {
        Reach::TooClose
    } else if d >= tier.far_limit() {
        Reach::TooFar
    } else {
        Reach::Fine
    }
}

#[must_use]
pub fn inaccuracy(frame: Option<Tier>) -> f64 {
    frame.map_or(NO_FRAME, Tier::inaccuracy)
}

#[must_use]
pub fn aim_spread(target: [f64; 3], inaccuracy: f64, r1: f64, r2: f64) -> [f64; 3] {
    let mut off = inaccuracy * r1;
    if r2 > 0.5 {
        off = -off;
    }
    [target[0] + off, target[1], target[2] + off]
}

#[must_use]
pub fn lock_height(value: i32) -> i32 {
    value.clamp(LOCK_MIN, LOCK_MAX)
}

fn registry_id(item: Item) -> u8 {
    match item {
        Item::Missile(id) => id,
        Item::Special(0) => 0,
        Item::Special(meta) => meta + 100,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Sync {
    Keep,

    Spawn(Box<Missile>),

    Remove,
}

#[must_use]
pub fn sync(
    held: Option<Item>,
    shielded: bool,
    flight: Option<u8>,
    spawn: [f64; 3],
    pad: Pos,
    accepts: fn(Payload) -> bool,
) -> Sync {
    let held = held.filter(|_| !shielded).map(registry_id);
    match (held, flight) {
        (Some(id), Some(flying)) if id == flying => Sync::Keep,
        (Some(id), None) => match Payload::from_id(id) {
            Some(payload) if accepts(payload) => {
                Sync::Spawn(Box::new(Missile::on_pad(payload, spawn, pad)))
            }
            _ => Sync::Keep,
        },
        (_, Some(_)) => Sync::Remove,
        (_, None) => Sync::Keep,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Disabled,
    NotConnected,
    Power,
    Empty,
    Invalid,
    TooClose,
    TooFar,
    Ready,
}

impl Status {
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::NotConnected => "Not connected!",
            Self::Power => "Insufficient electricity!",
            Self::Empty => "Missile silo is empty!",
            Self::Invalid => "Target is invalid!",
            Self::TooClose => "Target too close!",
            Self::TooFar => "Target too far!",
            Self::Ready => "Ready to launch!",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    pub tier: Tier,
    pub disabled: bool,
    pub joules: f64,

    pub platform: Option<(Pos, Tier)>,

    pub loaded: bool,
    pub target: Option<[f64; 3]>,
}

impl Panel {
    #[must_use]
    pub fn status(&self) -> Status {
        if self.disabled {
            return Status::Disabled;
        }
        let Some((base, tier)) = self.platform else {
            return Status::NotConnected;
        };
        if self.joules < self.tier.store().max_joules {
            return Status::Power;
        }
        if !self.loaded {
            return Status::Empty;
        }
        match self.target {
            None => Status::Invalid,
            Some(target) => match platform_reach(tier, base, target) {
                Reach::TooClose => Status::TooClose,
                Reach::TooFar => Status::TooFar,
                Reach::Fine => Status::Ready,
            },
        }
    }

    #[must_use]
    pub fn can_launch(&self) -> bool {
        self.status() == Status::Ready
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CruiseStatus {
    Disabled,
    NoPower,
    Empty,
    Invalid,
    Ready,
}

impl CruiseStatus {
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::NoPower => "No Power!",
            Self::Empty => "Silo Empty!",
            Self::Invalid => "Invalid Target!",
            Self::Ready => "Ready!",
        }
    }
}

#[must_use]
pub fn cruise_payload(payload: Payload) -> bool {
    matches!(payload, Payload::Kind(kind) if kind.tier() <= CRUISE_MAX_TIER)
}

#[must_use]
pub fn cruise_fits(item: Item) -> bool {
    Payload::from_id(registry_id(item)).is_some_and(cruise_payload)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cruise {
    pub at: Pos,
    pub disabled: bool,
    pub joules: f64,

    pub flight: bool,

    pub slot: Option<Item>,
    pub target: Option<[f64; 3]>,
}

impl Cruise {
    #[must_use]
    pub fn status(&self) -> CruiseStatus {
        if self.disabled {
            CruiseStatus::Disabled
        } else if self.joules < CRUISE_JOULES {
            CruiseStatus::NoPower
        } else if !self.flight {
            CruiseStatus::Empty
        } else if self.target.is_none() {
            CruiseStatus::Invalid
        } else {
            CruiseStatus::Ready
        }
    }

    #[must_use]
    pub fn can_launch(&self) -> bool {
        !self.disabled
            && self.flight
            && self.slot.is_some_and(cruise_fits)
            && self.joules >= CRUISE_JOULES
            && self
                .target
                .is_some_and(|t| ground_distance(self.at, t) >= CRUISE_MIN)
    }
}

#[must_use]
pub fn cruise_aim(at: Pos, target: [f64; 3]) -> [f64; 2] {
    let dx = target[0] - (f64::from(at[0]) + 0.5);
    let dz = target[2] - (f64::from(at[2]) + 0.5);
    let dy = target[1] - (f64::from(at[1]) + 0.5);
    let yaw = dz.atan2(dx).to_degrees();
    let pitch = (dy / dx.hypot(dz)).atan().to_degrees();
    [yaw, pitch]
}

#[must_use]
pub fn ease(current: f64, goal: f64) -> f64 {
    current + (goal - current) * EASE
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Registry {
    launchers: Vec<Pos>,
}

impl Registry {
    pub fn add(&mut self, pos: Pos) {
        if !self.launchers.contains(&pos) {
            self.launchers.push(pos);
        }
    }

    pub fn purge(&mut self, alive: impl Fn(Pos) -> bool) {
        self.launchers.retain(|p| alive(*p));
    }

    #[must_use]
    pub fn in_area(&self, min: [f64; 2], max: [f64; 2]) -> Vec<Pos> {
        self.launchers
            .iter()
            .copied()
            .filter(|p| {
                let (x, z) = (f64::from(p[0]), f64::from(p[2]));
                x > min[0] && x < max[0] && z > min[1] && z < max[1]
            })
            .collect()
    }
}

#[must_use]
pub fn tuned_near(
    listeners: &Listeners,
    dimension: &str,
    frequency: Frequency,
    center: Pos,
    range: f64,
) -> Vec<Pos> {
    listeners.within(dimension, frequency, center, range)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reach_is_checked_on_the_ground_plane() {
        let base = [0, 64, 0];
        assert_eq!(
            platform_reach(Tier::One, base, [9.0, 64.0, 0.0]),
            Reach::TooClose
        );
        assert_eq!(
            platform_reach(Tier::One, base, [999.0, 64.0, 0.0]),
            Reach::Fine
        );
        assert_eq!(
            platform_reach(Tier::One, base, [1000.0, 64.0, 0.0]),
            Reach::TooFar
        );
        assert_eq!(
            platform_reach(Tier::Three, base, [5000.0, 0.0, 0.0]),
            Reach::Fine
        );
    }

    #[test]
    fn purge_drops_dead_launchers_in_one_pass() {
        let mut r = Registry::default();
        for p in [[1, 0, 1], [2, 0, 2], [3, 0, 3]] {
            r.add(p);
        }
        r.purge(|p| p[0] == 3);
        assert_eq!(r.in_area([0.0, 0.0], [10.0, 10.0]), vec![[3, 0, 3]]);
    }
}
