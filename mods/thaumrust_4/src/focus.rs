use crate::aspect::AspectList;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FocusKind {
    Fire,
    Frost,
    Shock,
    Hellbat,
    Trade,
    Excavation,
    Warding,
    Primal,
    PortableHole,
    Pech,
}

impl FocusKind {
    pub const ALL: [FocusKind; 10] = [
        FocusKind::Fire,
        FocusKind::Frost,
        FocusKind::Shock,
        FocusKind::Hellbat,
        FocusKind::Trade,
        FocusKind::Excavation,
        FocusKind::Warding,
        FocusKind::Primal,
        FocusKind::PortableHole,
        FocusKind::Pech,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Fire => "focus_fire",
            Self::Frost => "focus_frost",
            Self::Shock => "focus_shock",
            Self::Hellbat => "focus_hellbat",
            Self::Trade => "focus_trade",
            Self::Excavation => "focus_excavation",
            Self::Warding => "focus_warding",
            Self::Primal => "focus_primal",
            Self::PortableHole => "focus_portable_hole",
            Self::Pech => "focus_pech",
        }
    }

    pub fn base_cost(self) -> &'static [(&'static str, i32)] {
        match self {
            Self::Fire => &[("ignis", 10)],
            Self::Frost => &[("aqua", 5), ("ignis", 2), ("perditio", 2)],
            Self::Shock => &[("aer", 25)],
            Self::Hellbat => &[("ignis", 200), ("perditio", 100), ("aer", 100)],
            Self::Trade => &[("perditio", 5), ("terra", 5), ("ordo", 5)],
            Self::Excavation => &[("terra", 15)],
            Self::Warding => &[("terra", 25), ("ordo", 25), ("aqua", 10)],
            Self::Primal => &[
                ("aer", 50),
                ("terra", 50),
                ("ignis", 50),
                ("aqua", 50),
                ("ordo", 50),
                ("perditio", 50),
            ],
            Self::PortableHole => &[("perditio", 10), ("aer", 10)],
            Self::Pech => &[("terra", 10), ("perditio", 10), ("aqua", 10)],
        }
    }

    pub fn cooldown(self) -> u32 {
        match self {
            Self::Fire | Self::Trade | Self::Excavation | Self::Warding | Self::PortableHole => 0,
            Self::Frost => 4,
            Self::Shock | Self::Pech => 5,
            Self::Primal => 10,
            Self::Hellbat => 20,
        }
    }

    pub fn held(self) -> bool {
        matches!(self, Self::Fire | Self::Excavation)
    }

    pub fn colour(self) -> u32 {
        match self {
            Self::Fire => 15028484,
            Self::Frost => 5204428,
            Self::Shock => 10466239,
            Self::Hellbat => 14431746,
            Self::Trade => 0x9C8A4E,
            Self::Excavation => 409606,
            Self::Warding => 16771535,
            Self::Primal => 10854849,
            Self::PortableHole => 594985,
            Self::Pech => 2267460,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upgrade {
    pub id: &'static str,
    pub name: &'static str,
    pub foci: &'static [(FocusKind, u8)],
    pub conflicts: &'static [&'static str],
    pub max_rank: u8,
    pub aspects: &'static [(&'static str, i32)],
}

impl Upgrade {
    pub fn first_rank(&self, kind: FocusKind) -> Option<u8> {
        self.foci.iter().find(|(k, _)| *k == kind).map(|(_, r)| *r)
    }

    pub fn aspects_at(&self, rank: u8) -> AspectList {
        let mut list = AspectList::new();
        for &(tag, amount) in self.aspects {
            list.add(tag, amount * i32::from(rank));
        }
        list
    }

    pub fn xp_price(&self, rank: u8) -> u32 {
        u32::from(rank)
    }
}

pub const UPGRADES: &[Upgrade] = &[
    Upgrade {
        id: "potency",
        name: "Potency",
        foci: &[
            (FocusKind::Fire, 1),
            (FocusKind::Frost, 1),
            (FocusKind::Shock, 1),
            (FocusKind::Hellbat, 1),
            (FocusKind::Pech, 1),
            (FocusKind::Primal, 1),
        ],
        conflicts: &[],
        max_rank: 5,
        aspects: &[("weapon", 1)],
    },
    Upgrade {
        id: "frugal",
        name: "Frugal",
        foci: &[
            (FocusKind::Fire, 1),
            (FocusKind::Frost, 1),
            (FocusKind::Shock, 1),
            (FocusKind::Hellbat, 1),
            (FocusKind::Trade, 1),
            (FocusKind::Excavation, 1),
            (FocusKind::Warding, 1),
            (FocusKind::Primal, 1),
            (FocusKind::PortableHole, 1),
            (FocusKind::Pech, 1),
        ],
        conflicts: &[],
        max_rank: 5,
        aspects: &[("hunger", 1)],
    },
    Upgrade {
        id: "treasure",
        name: "Treasure",
        foci: &[(FocusKind::Excavation, 1)],
        conflicts: &["silk_touch"],
        max_rank: 5,
        aspects: &[("greed", 1)],
    },
    Upgrade {
        id: "enlarge",
        name: "Enlarge",
        foci: &[
            (FocusKind::Shock, 1),
            (FocusKind::Warding, 1),
            (FocusKind::PortableHole, 1),
        ],
        conflicts: &[],
        max_rank: 5,
        aspects: &[("travel", 1)],
    },
    Upgrade {
        id: "alchemists_fire",
        name: "Alchemist's Fire",
        foci: &[(FocusKind::Fire, 1)],
        conflicts: &["alchemists_frost"],
        max_rank: 1,
        aspects: &[("energy", 1), ("slime", 1)],
    },
    Upgrade {
        id: "alchemists_frost",
        name: "Alchemist's Frost",
        foci: &[(FocusKind::Frost, 1)],
        conflicts: &["alchemists_fire"],
        max_rank: 1,
        aspects: &[("cold", 1), ("trap", 1)],
    },
    Upgrade {
        id: "architect",
        name: "Architect",
        foci: &[(FocusKind::Trade, 2), (FocusKind::Warding, 2)],
        conflicts: &[],
        max_rank: 1,
        aspects: &[("craft", 1)],
    },
    Upgrade {
        id: "extend",
        name: "Extend",
        foci: &[(FocusKind::PortableHole, 1), (FocusKind::Pech, 2)],
        conflicts: &[],
        max_rank: 5,
        aspects: &[("exchange", 1)],
    },
    Upgrade {
        id: "silk_touch",
        name: "Silk Touch",
        foci: &[(FocusKind::Excavation, 1)],
        conflicts: &["treasure"],
        max_rank: 1,
        aspects: &[("greed", 1)],
    },
];

pub fn upgrade(id: &str) -> Option<&'static Upgrade> {
    UPGRADES.iter().find(|u| u.id == id)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusStack {
    pub kind: FocusKind,
    pub upgrades: BTreeMap<String, u8>,
}

impl FocusStack {
    pub fn new(kind: FocusKind) -> Self {
        Self {
            kind,
            upgrades: BTreeMap::new(),
        }
    }

    pub fn rank(&self, id: &str) -> u8 {
        self.upgrades.get(id).copied().unwrap_or(0)
    }

    pub fn frugal(&self) -> u8 {
        self.rank("frugal")
    }

    pub fn potency(&self) -> u8 {
        self.rank("potency")
    }

    pub fn cooldown(&self) -> u32 {
        self.kind.cooldown()
    }

    pub fn total_cost(&self) -> AspectList {
        let scale = (10 - i32::from(self.frugal())).max(1);
        let mut list = AspectList::new();
        for &(tag, amount) in self.kind.base_cost() {
            list.add(tag, amount * scale / 10);
        }
        list
    }

    pub fn offered_at(&self, rank: u8) -> Vec<&'static Upgrade> {
        UPGRADES
            .iter()
            .filter(|u| {
                u.first_rank(self.kind).is_some_and(|first| first <= rank)
                    && self.rank(u.id) < u.max_rank
                    && !u.conflicts.iter().any(|c| self.rank(c) > 0)
            })
            .collect()
    }
}
