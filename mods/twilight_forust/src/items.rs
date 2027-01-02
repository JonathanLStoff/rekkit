pub const LIFE_II: &str = "twilight_forust:charm_of_life_2";
pub const LIFE_I: &str = "twilight_forust:charm_of_life_1";
pub const KEEP_III: &str = "twilight_forust:charm_of_keeping_3";
pub const KEEP_II: &str = "twilight_forust:charm_of_keeping_2";
pub const KEEP_I: &str = "twilight_forust:charm_of_keeping_1";
pub const TOWER_KEY: &str = "twilight_forust:tower_key";
pub const POWDER: &str = "twilight_forust:transformation_powder";

pub const HOTBAR_END: u32 = 9;
pub const ARMOUR: std::ops::RangeInclusive<u32> = 36..=39;
pub const OFFHAND: u32 = 40;

pub fn keep_tier(id: &str) -> Option<u8> {
    match id {
        KEEP_III => Some(3),
        KEEP_II => Some(2),
        KEEP_I => Some(1),
        _ => None,
    }
}

pub fn life_tier(id: &str) -> Option<u8> {
    match id {
        LIFE_II => Some(2),
        LIFE_I => Some(1),
        _ => None,
    }
}

pub fn kept_slot(tier: u8, slot: u32, selected: u32) -> bool {
    tier >= 3
        || ARMOUR.contains(&slot)
        || (tier == 2 && slot < HOTBAR_END)
        || (tier == 1 && slot == selected)
}

pub const PAIRS: &[(&str, &str)] = &[
    ("twilight_forust:minotaur", "minecraft:zombified_piglin"),
    ("twilight_forust:deer", "minecraft:cow"),
    ("twilight_forust:bighorn", "minecraft:sheep"),
    ("twilight_forust:boar", "minecraft:pig"),
    ("twilight_forust:raven", "minecraft:chicken"),
    ("twilight_forust:hostile_wolf", "minecraft:wolf"),
    ("twilight_forust:penguin", "minecraft:squid"),
    ("twilight_forust:hedge_spider", "minecraft:spider"),
    ("twilight_forust:swarm_spider", "minecraft:cave_spider"),
    ("twilight_forust:wraith", "minecraft:skeleton"),
    ("twilight_forust:redcap", "minecraft:zombie"),
    ("twilight_forust:skeleton_druid", "minecraft:skeleton"),
];

pub fn partner(kind: &str) -> Option<&'static str> {
    PAIRS.iter().find_map(|&(a, b)| {
        if a == kind {
            Some(b)
        } else if b == kind {
            Some(a)
        } else {
            None
        }
    })
}

pub const FIERY_PICK: &str = "twilight_forust:fiery_pick";
pub const FIERY_SWORD: &str = "twilight_forust:fiery_sword";
pub const MAZEBREAKER: &str = "twilight_forust:mazebreaker_pick";
pub const MINOTAUR_AXE: &str = "twilight_forust:minotaur_axe";
