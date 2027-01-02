#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Inform,
    Expel,
    Search,
    KillAny,
    KillHostile,
    KillFriendly,
}

impl Action {
    pub const ALL: [Action; 6] = [
        Action::Inform,
        Action::Expel,
        Action::Search,
        Action::KillAny,
        Action::KillHostile,
        Action::KillFriendly,
    ];

    pub fn from_index(index: i64) -> Self {
        usize::try_from(index)
            .ok()
            .and_then(|at| Self::ALL.get(at).copied())
            .unwrap_or(Action::Inform)
    }

    pub fn index(self) -> i64 {
        Self::ALL
            .iter()
            .position(|action| *action == self)
            .map_or(0, |at| at as i64)
    }

    pub fn next(self) -> Self {
        Self::from_index((self.index() + 1) % Self::ALL.len() as i64)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scan {
    Banned,
    Allowed,
}

impl Scan {
    pub fn from_index(index: i64) -> Self {
        if index == 1 {
            Scan::Allowed
        } else {
            Scan::Banned
        }
    }

    pub fn index(self) -> i64 {
        match self {
            Scan::Banned => 0,
            Scan::Allowed => 1,
        }
    }

    pub fn seizes(self, listed: bool) -> bool {
        match self {
            Scan::Banned => listed,
            Scan::Allowed => !listed,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Hostile,
    Neutral,
    Friendly,
    Spared,
}

const HOSTILE: &[&str] = &[
    "zombie",
    "zombie_villager",
    "husk",
    "drowned",
    "skeleton",
    "stray",
    "wither_skeleton",
    "bogged",
    "creeper",
    "spider",
    "cave_spider",
    "witch",
    "slime",
    "magma_cube",
    "ghast",
    "blaze",
    "phantom",
    "guardian",
    "elder_guardian",
    "shulker",
    "vindicator",
    "pillager",
    "ravager",
    "evoker",
    "vex",
    "silverfish",
    "endermite",
    "hoglin",
    "zoglin",
    "zombified_piglin",
    "warden",
    "breeze",
];

const NEUTRAL: &[&str] = &[
    "enderman",
    "wolf",
    "bee",
    "iron_golem",
    "polar_bear",
    "llama",
    "trader_llama",
    "goat",
    "dolphin",
    "piglin",
    "panda",
];

const SPARED: &[&str] = &["villager", "wandering_trader"];

pub fn class(kind: &str) -> Class {
    let name = kind.strip_prefix("minecraft:").unwrap_or(kind);
    if HOSTILE.contains(&name) {
        Class::Hostile
    } else if NEUTRAL.contains(&name) {
        Class::Neutral
    } else if SPARED.contains(&name) {
        Class::Spared
    } else {
        Class::Friendly
    }
}

pub fn targets(action: Action, class: Class) -> bool {
    match action {
        Action::KillAny => class != Class::Spared,
        Action::KillHostile => class == Class::Hostile,
        Action::KillFriendly => class == Class::Friendly,
        Action::Inform | Action::Expel | Action::Search => false,
    }
}

pub const RANGE: i32 = 10;
pub const EXPEL_DAMAGE: f32 = 20.0;
pub const KILL_COST: u64 = 10_000;
pub const SEIZE_COST: u64 = 1_000;
pub const SLOTS: usize = 35;
pub const LIST: std::ops::RangeInclusive<usize> = 5..=12;
pub const STORAGE: std::ops::RangeInclusive<usize> = 15..=34;
