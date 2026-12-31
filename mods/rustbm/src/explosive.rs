use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Condensed,
    Shrapnel,
    Incendiary,
    Chemical,
    Anvil,
    Repulsive,
    Attractive,
    Fragmentation,
    Contagious,
    Sonic,
    Breaching,
    Rejuvenation,
    Thermobaric,
    Nuclear,
    Emp,
    Exothermic,
    Endothermic,
    AntiGravitational,
    Ender,
    Hypersonic,
    Antimatter,
    RedMatter,

    SMine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub id: u8,

    pub tier: u8,

    pub radius: u32,

    pub energy: u32,

    pub fuse: u32,

    pub interval: Option<u32>,
}

const TABLE: [Row; 23] = [
    Row {
        id: 0,
        tier: 1,
        radius: 2,
        energy: 4000,
        fuse: 1,
        interval: None,
    },
    Row {
        id: 1,
        tier: 1,
        radius: 20,
        energy: 0,
        fuse: 100,
        interval: None,
    },
    Row {
        id: 2,
        tier: 1,
        radius: 14,
        energy: 1000,
        fuse: 100,
        interval: None,
    },
    Row {
        id: 3,
        tier: 1,
        radius: 14,
        energy: 0,
        fuse: 100,
        interval: None,
    },
    Row {
        id: 4,
        tier: 1,
        radius: 20,
        energy: 0,
        fuse: 100,
        interval: None,
    },
    Row {
        id: 5,
        tier: 1,
        radius: 16,
        energy: 2000,
        fuse: 120,
        interval: None,
    },
    Row {
        id: 6,
        tier: 1,
        radius: 16,
        energy: 2000,
        fuse: 120,
        interval: None,
    },
    Row {
        id: 7,
        tier: 2,
        radius: 20,
        energy: 0,
        fuse: 100,
        interval: None,
    },
    Row {
        id: 8,
        tier: 2,
        radius: 20,
        energy: 0,
        fuse: 100,
        interval: None,
    },
    Row {
        id: 9,
        tier: 2,
        radius: 8,
        energy: 0,
        fuse: 100,
        interval: Some(4),
    },
    Row {
        id: 10,
        tier: 2,
        radius: 6,
        energy: 6000,
        fuse: 10,
        interval: None,
    },
    Row {
        id: 11,
        tier: 2,
        radius: 16,
        energy: 0,
        fuse: 100,
        interval: None,
    },
    Row {
        id: 12,
        tier: 2,
        radius: 20,
        energy: 80000,
        fuse: 120,
        interval: Some(1),
    },
    Row {
        id: 13,
        tier: 3,
        radius: 35,
        energy: 100000,
        fuse: 200,
        interval: Some(1),
    },
    Row {
        id: 14,
        tier: 3,
        radius: 50,
        energy: 0,
        fuse: 100,
        interval: None,
    },
    Row {
        id: 15,
        tier: 3,
        radius: 5,
        energy: 1000,
        fuse: 100,
        interval: Some(5),
    },
    Row {
        id: 16,
        tier: 3,
        radius: 40,
        energy: 0,
        fuse: 100,
        interval: Some(5),
    },
    Row {
        id: 17,
        tier: 3,
        radius: 15,
        energy: 0,
        fuse: 100,
        interval: Some(1),
    },
    Row {
        id: 18,
        tier: 3,
        radius: 20,
        energy: 0,
        fuse: 100,
        interval: Some(1),
    },
    Row {
        id: 19,
        tier: 3,
        radius: 12,
        energy: 500,
        fuse: 100,
        interval: Some(4),
    },
    Row {
        id: 20,
        tier: 4,
        radius: 40,
        energy: 1000000,
        fuse: 300,
        interval: Some(1),
    },
    Row {
        id: 21,
        tier: 4,
        radius: 35,
        energy: 4000,
        fuse: 100,
        interval: Some(1),
    },
    Row {
        id: 25,
        tier: 2,
        radius: 20,
        energy: 2000,
        fuse: 40,
        interval: Some(1),
    },
];

impl Kind {
    pub const ALL: [Kind; 23] = [
        Kind::Condensed,
        Kind::Shrapnel,
        Kind::Incendiary,
        Kind::Chemical,
        Kind::Anvil,
        Kind::Repulsive,
        Kind::Attractive,
        Kind::Fragmentation,
        Kind::Contagious,
        Kind::Sonic,
        Kind::Breaching,
        Kind::Rejuvenation,
        Kind::Thermobaric,
        Kind::Nuclear,
        Kind::Emp,
        Kind::Exothermic,
        Kind::Endothermic,
        Kind::AntiGravitational,
        Kind::Ender,
        Kind::Hypersonic,
        Kind::Antimatter,
        Kind::RedMatter,
        Kind::SMine,
    ];

    #[must_use]
    fn row(self) -> &'static Row {
        &TABLE[self as usize]
    }

    #[must_use]
    pub fn id(self) -> u8 {
        self.row().id
    }

    #[must_use]
    pub fn from_id(id: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }

    #[must_use]
    pub fn tier(self) -> u8 {
        self.row().tier
    }

    #[must_use]
    pub fn fuse(self) -> u32 {
        self.row().fuse
    }

    #[must_use]
    pub fn radius(self) -> u32 {
        self.row().radius
    }

    #[must_use]
    pub fn energy(self) -> u32 {
        self.row().energy
    }

    #[must_use]
    pub fn interval(self) -> Option<u32> {
        self.row().interval
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stage {
    EmpWave,
    EmpSignal,
    Conflagration,
    Decay,
    Mutation,
    Frost,
}

impl Stage {
    #[must_use]
    pub fn id(self) -> u8 {
        26 + (self as u8)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum What {
    Kind(Kind),
    Stage(Stage),
}

impl Kind {
    #[must_use]
    pub fn block(self) -> &'static str {
        match self {
            Kind::Condensed => "condensed_explosives",
            Kind::Shrapnel => "shrapnel_explosives",
            Kind::Incendiary => "incendiary_explosives",
            Kind::Chemical => "chemical_explosives",
            Kind::Anvil => "anvil_explosives",
            Kind::Repulsive => "repulsive_explosives",
            Kind::Attractive => "attractive_explosives",
            Kind::Fragmentation => "fragmentation_explosives",
            Kind::Contagious => "contagious_explosives",
            Kind::Sonic => "sonic_explosives",
            Kind::Breaching => "breaching_explosives",
            Kind::Rejuvenation => "rejuvenation_explosives",
            Kind::Thermobaric => "thermobaric_explosives",
            Kind::Nuclear => "nuclear_explosives",
            Kind::Emp => "emp_explosives",
            Kind::Exothermic => "exothermic_explosives",
            Kind::Endothermic => "endothermic_explosives",
            Kind::AntiGravitational => "anti_gravitational_explosives",
            Kind::Ender => "ender_explosives",
            Kind::Hypersonic => "hypersonic_explosives",
            Kind::Antimatter => "antimatter_explosives",
            Kind::RedMatter => "red_matter_explosives",
            Kind::SMine => "s_mine",
        }
    }
}

#[must_use]
pub fn blast_fuse(kind: Kind, thousandths: u32) -> u32 {
    kind.fuse() / 2 + kind.fuse() * (thousandths % 1000) / 4000
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Facing {
    pub const ALL: [Facing; 6] = [
        Facing::Down,
        Facing::Up,
        Facing::North,
        Facing::South,
        Facing::West,
        Facing::East,
    ];

    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    #[must_use]
    pub fn index(self) -> u8 {
        self as u8
    }

    #[must_use]
    pub fn turned(self) -> Self {
        match self {
            Facing::Down => Facing::North,
            Facing::Up => Facing::Down,
            Facing::North => Facing::East,
            Facing::South => Facing::West,
            Facing::West => Facing::Up,
            Facing::East => Facing::South,
        }
    }

    #[must_use]
    pub fn step(self) -> [i32; 3] {
        match self {
            Facing::Down => [0, -1, 0],
            Facing::Up => [0, 1, 0],
            Facing::North => [0, 0, -1],
            Facing::South => [0, 0, 1],
            Facing::West => [-1, 0, 0],
            Facing::East => [1, 0, 0],
        }
    }

    #[must_use]
    pub fn placed(yaw: f32, near: bool, above: f64) -> Self {
        if near && above > 2.0 {
            return Facing::Up;
        }
        if near && above < 0.0 {
            return Facing::Down;
        }
        let quarter = ((yaw * 4.0 / 360.0 + 0.5).floor() as i32) & 3;
        [Facing::North, Facing::East, Facing::South, Facing::West][quarter as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_22_kinds_and_the_s_mine() {
        assert_eq!(TABLE.len(), Kind::ALL.len());
        assert_eq!(Kind::ALL.iter().filter(|k| k.id() <= 21).count(), 22);
        assert_eq!(Kind::SMine.id(), 25);
        assert!(Kind::ALL.windows(2).all(|w| w[0].id() < w[1].id()));
    }

    #[test]
    fn ids_round_trip() {
        for kind in Kind::ALL {
            assert_eq!(Kind::from_id(kind.id()), Some(kind));
        }
        for id in [22, 23, 24, 26] {
            assert_eq!(Kind::from_id(id), None);
        }
    }

    #[test]
    fn known_numbers() {
        let nuclear = (
            Kind::Nuclear.id(),
            Kind::Nuclear.tier(),
            Kind::Nuclear.radius(),
        );
        assert_eq!(nuclear, (13, 3, 35));
        assert_eq!(Kind::Nuclear.energy(), 100_000);
        assert_eq!(Kind::Nuclear.fuse(), 200);
        assert_eq!(Kind::Condensed.fuse(), 1);
        assert_eq!(Kind::Sonic.interval(), Some(4));
    }
}
