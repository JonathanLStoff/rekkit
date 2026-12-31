use crate::kind::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Wood,
    Chest(Kind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upgrade {
    pub name: &'static str,
    pub from: Source,
    pub to: Kind,
}

pub const UPGRADES: [Upgrade; 9] = [
    Upgrade {
        name: "wood_iron_upgrade",
        from: Source::Wood,
        to: Kind::Iron,
    },
    Upgrade {
        name: "wood_copper_upgrade",
        from: Source::Wood,
        to: Kind::Copper,
    },
    Upgrade {
        name: "copper_iron_upgrade",
        from: Source::Chest(Kind::Copper),
        to: Kind::Iron,
    },
    Upgrade {
        name: "copper_silver_upgrade",
        from: Source::Chest(Kind::Copper),
        to: Kind::Silver,
    },
    Upgrade {
        name: "iron_gold_upgrade",
        from: Source::Chest(Kind::Iron),
        to: Kind::Gold,
    },
    Upgrade {
        name: "silver_gold_upgrade",
        from: Source::Chest(Kind::Silver),
        to: Kind::Gold,
    },
    Upgrade {
        name: "gold_diamond_upgrade",
        from: Source::Chest(Kind::Gold),
        to: Kind::Diamond,
    },
    Upgrade {
        name: "diamond_crystal_upgrade",
        from: Source::Chest(Kind::Diamond),
        to: Kind::Crystal,
    },
    Upgrade {
        name: "diamond_obsidian_upgrade",
        from: Source::Chest(Kind::Diamond),
        to: Kind::Obsidian,
    },
];
