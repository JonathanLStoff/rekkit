use crate::world::{Pos, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Rune,

    UpgradeSlot,

    Pillar,

    Glowstone,

    Bloodstone,

    Beacon,

    Crystal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    At(Pos, Need),

    Corners {
        a: i32,
        y0: i32,
        y1: i32,
        need: Need,
    },

    Walls {
        a: i32,
        y: i32,
        from: i32,
        to: i32,
        need: Need,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Built(u8),

    NotLoaded,
}

const RUNE_IDS: [&str; 10] = [
    "blood_magic:blood_rune",
    "blood_magic:speed_rune",
    "blood_magic:efficiency_rune",
    "blood_magic:rune_of_acceleration",
    "blood_magic:rune_of_augmented_capacity",
    "blood_magic:rune_of_dislocation",
    "blood_magic:rune_of_sacrifice",
    "blood_magic:rune_of_self_sacrifice",
    "blood_magic:rune_of_superior_capacity",
    "blood_magic:rune_of_the_orb",
];
const GLOWSTONE: &str = "minecraft:glowstone";
const BLOODSTONE_BRICK: &str = "blood_magic:bloodstone_brick";
const LARGE_BLOODSTONE_BRICK: &str = "blood_magic:large_bloodstone_brick";
const BEACON: &str = "minecraft:beacon";
const CRYSTAL: &str = "blood_magic:crystal_cluster";

const TIER2: &[Part] = &[
    Part::At([-1, -1, -1], Need::Rune),
    Part::At([0, -1, -1], Need::UpgradeSlot),
    Part::At([1, -1, -1], Need::Rune),
    Part::At([-1, -1, 0], Need::UpgradeSlot),
    Part::At([1, -1, 0], Need::UpgradeSlot),
    Part::At([-1, -1, 1], Need::Rune),
    Part::At([0, -1, 1], Need::UpgradeSlot),
    Part::At([1, -1, 1], Need::Rune),
];

const TIER3: &[Part] = &[
    Part::At([-1, -1, -1], Need::UpgradeSlot),
    Part::At([0, -1, -1], Need::UpgradeSlot),
    Part::At([1, -1, -1], Need::UpgradeSlot),
    Part::At([-1, -1, 0], Need::UpgradeSlot),
    Part::At([1, -1, 0], Need::UpgradeSlot),
    Part::At([-1, -1, 1], Need::UpgradeSlot),
    Part::At([0, -1, 1], Need::UpgradeSlot),
    Part::At([1, -1, 1], Need::UpgradeSlot),
    Part::Corners {
        a: 3,
        y0: -1,
        y1: 0,
        need: Need::Pillar,
    },
    Part::Corners {
        a: 3,
        y0: 1,
        y1: 1,
        need: Need::Glowstone,
    },
    Part::Walls {
        a: 3,
        y: -2,
        from: -2,
        to: 2,
        need: Need::UpgradeSlot,
    },
];

const TIER4_ADD: &[Part] = &[
    Part::Walls {
        a: 5,
        y: -3,
        from: -3,
        to: 3,
        need: Need::UpgradeSlot,
    },
    Part::Corners {
        a: 5,
        y0: -2,
        y1: 1,
        need: Need::Pillar,
    },
    Part::Corners {
        a: 5,
        y0: 2,
        y1: 2,
        need: Need::Bloodstone,
    },
];

const TIER5_ADD: &[Part] = &[
    Part::Corners {
        a: 8,
        y0: -3,
        y1: -3,
        need: Need::Beacon,
    },
    Part::Walls {
        a: 8,
        y: -4,
        from: -6,
        to: 6,
        need: Need::UpgradeSlot,
    },
];

const TIER6_ADD: &[Part] = &[
    Part::Corners {
        a: 11,
        y0: -4,
        y1: 2,
        need: Need::Pillar,
    },
    Part::Corners {
        a: 11,
        y0: 3,
        y1: 3,
        need: Need::Crystal,
    },
    Part::Walls {
        a: 11,
        y: -5,
        from: -9,
        to: 9,
        need: Need::UpgradeSlot,
    },
];

fn parts(tier: u8) -> &'static [&'static [Part]] {
    match tier {
        2 => &[TIER2],
        3 => &[TIER3],
        4 => &[TIER3, TIER4_ADD],
        5 => &[TIER3, TIER4_ADD, TIER5_ADD],
        6 => &[TIER3, TIER4_ADD, TIER5_ADD, TIER6_ADD],
        _ => &[],
    }
}

pub fn layout(tier: u8) -> Vec<(Pos, Need)> {
    let mut out = Vec::new();
    for part in parts(tier).iter().flat_map(|list| list.iter()) {
        match *part {
            Part::At(pos, need) => out.push((pos, need)),
            Part::Corners { a, y0, y1, need } => {
                for y in y0..=y1 {
                    for (x, z) in [(a, a), (a, -a), (-a, a), (-a, -a)] {
                        out.push(([x, y, z], need));
                    }
                }
            }
            Part::Walls {
                a,
                y,
                from,
                to,
                need,
            } => {
                for i in from..=to {
                    for pos in [[a, y, i], [-a, y, i], [i, y, a], [i, y, -a]] {
                        out.push((pos, need));
                    }
                }
            }
        }
    }
    out
}

fn meets(need: Need, id: &str) -> bool {
    match need {
        Need::Pillar => !matches!(
            id,
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
        ),
        Need::Rune | Need::UpgradeSlot => RUNE_IDS.contains(&id),
        Need::Glowstone => id == GLOWSTONE,
        Need::Bloodstone => id == BLOODSTONE_BRICK || id == LARGE_BLOODSTONE_BRICK,
        Need::Beacon => id == BEACON,
        Need::Crystal => id == CRYSTAL,
    }
}

enum Check {
    Complete,

    Missing,

    Unloaded,
}

fn check(view: &dyn View, altar: Pos, tier: u8) -> Check {
    let mut unloaded = false;
    for (offset, need) in layout(tier) {
        let pos = [
            altar[0] + offset[0],
            altar[1] + offset[1],
            altar[2] + offset[2],
        ];
        match view.block(pos) {
            None => unloaded = true,
            Some(cell) if meets(need, &cell.id) => {}
            Some(_) => return Check::Missing,
        }
    }
    if unloaded {
        Check::Unloaded
    } else {
        Check::Complete
    }
}

pub fn tier_at(view: &dyn View, altar: Pos) -> Tier {
    for tier in (2u8..=6).rev() {
        match check(view, altar, tier) {
            Check::Complete => return Tier::Built(tier),
            Check::Missing => {}
            Check::Unloaded => return Tier::NotLoaded,
        }
    }
    Tier::Built(1)
}
