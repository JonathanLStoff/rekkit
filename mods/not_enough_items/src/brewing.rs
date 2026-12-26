//! The brewing recipes of `BrewingRecipeHandler`: a potion and an ingredient make a potion, with blaze powder as
//! the stand's fuel. shortcut: the vanilla mixes are written here from the known table, not read from the game's
//! data, and are unverified against Minecraft 26.4.1; upgrade: read the game's brewing recipes when the engine lists them.

use crate::recipes::{Recipe, Slot};

/// The recipe type a brewing entry is listed under.
pub const KIND: &str = "minecraft:brewing";
const POTION: &str = "minecraft:potion";
const WATER: &str = "minecraft:water";
const AWKWARD: &str = "minecraft:awkward";
const BLAZE: &str = "minecraft:blaze_powder";

/// (ingredient, potion before, potion after): the base mixes.
const MIXES: &[(&str, &str, &str)] = &[
    ("minecraft:nether_wart", WATER, AWKWARD),
    (
        "minecraft:glistering_melon_slice",
        AWKWARD,
        "minecraft:healing",
    ),
    ("minecraft:golden_carrot", AWKWARD, "minecraft:night_vision"),
    (
        "minecraft:magma_cream",
        AWKWARD,
        "minecraft:fire_resistance",
    ),
    ("minecraft:sugar", AWKWARD, "minecraft:swiftness"),
    ("minecraft:rabbit_foot", AWKWARD, "minecraft:leaping"),
    ("minecraft:pufferfish", AWKWARD, "minecraft:water_breathing"),
    (
        "minecraft:turtle_helmet",
        AWKWARD,
        "minecraft:turtle_master",
    ),
    (
        "minecraft:phantom_membrane",
        AWKWARD,
        "minecraft:slow_falling",
    ),
    ("minecraft:blaze_powder", AWKWARD, "minecraft:strength"),
    ("minecraft:ghast_tear", AWKWARD, "minecraft:regeneration"),
    (
        "minecraft:fermented_spider_eye",
        "minecraft:swiftness",
        "minecraft:slowness",
    ),
    (
        "minecraft:fermented_spider_eye",
        "minecraft:healing",
        "minecraft:harming",
    ),
    (
        "minecraft:fermented_spider_eye",
        "minecraft:night_vision",
        "minecraft:invisibility",
    ),
];

/// Potions with a level II (glowstone dust) version: `strong_` plus the name.
const STRONG: &[&str] = &[
    "healing",
    "harming",
    "swiftness",
    "leaping",
    "strength",
    "regeneration",
    "slowness",
    "turtle_master",
];
/// Potions with an extended (redstone dust) version: `long_` plus the name.
const LONG: &[&str] = &[
    "night_vision",
    "invisibility",
    "fire_resistance",
    "water_breathing",
    "slow_falling",
    "swiftness",
    "leaping",
    "slowness",
    "strength",
    "regeneration",
    "turtle_master",
];

/// Every brewing recipe: the base mixes, then level II and extended versions of the potions above.
pub fn recipes() -> Vec<Recipe> {
    let mut out: Vec<Recipe> = MIXES
        .iter()
        .map(|&(i, from, to)| mix(i, from, to))
        .collect();
    for name in STRONG {
        out.push(mix(
            "minecraft:glowstone_dust",
            &format!("minecraft:{name}"),
            &format!("minecraft:strong_{name}"),
        ));
    }
    for name in LONG {
        out.push(mix(
            "minecraft:redstone",
            &format!("minecraft:{name}"),
            &format!("minecraft:long_{name}"),
        ));
    }
    out
}

/// One brewing entry: the ingredient, the potion before and after, and the blaze powder of the stand.
fn mix(ingredient: &str, from: &str, to: &str) -> Recipe {
    Recipe {
        id: String::new(),
        kind: KIND.into(),
        width: 3,
        slots: vec![
            Slot {
                items: vec![ingredient.into()],
                potion: None,
            },
            Slot {
                items: vec![POTION.into()],
                potion: Some(from.into()),
            },
            Slot {
                items: vec![BLAZE.into()],
                potion: None,
            },
        ],
        result: Some((POTION.into(), 1)),
        result_potion: Some(to.into()),
        time: None,
        experience: None,
    }
}
