use crate::altar::cycle::Recipe;

pub struct Row {
    pub input: &'static str,
    pub min_tier: u8,
    pub result: Option<(&'static str, u32)>,
    pub recipe: Recipe,
}

const fn craft(
    input: &'static str,
    min_tier: u8,
    result: &'static str,
    lp: i32,
    consumption: i32,
    drain: i32,
) -> Row {
    Row {
        input,
        min_tier,
        result: Some((result, 1)),
        recipe: Recipe {
            liquid_required: lp,
            can_be_filled: false,
            consumption,
            drain,
        },
    }
}

const fn fill(orb: &'static str, min_tier: u8, consumption: i32) -> Row {
    Row {
        input: orb,
        min_tier,
        result: None,
        recipe: Recipe {
            liquid_required: 0,
            can_be_filled: true,
            consumption,
            drain: 0,
        },
    }
}

pub const ROWS: &[Row] = &[
    craft(
        "minecraft:diamond",
        1,
        "blood_magic:weak_blood_orb",
        2000,
        2,
        1,
    ),
    craft(
        "minecraft:emerald",
        2,
        "blood_magic:apprentice_blood_orb",
        5000,
        5,
        5,
    ),
    craft(
        "minecraft:gold_block",
        3,
        "blood_magic:magicians_blood_orb",
        25000,
        20,
        20,
    ),
    craft(
        "blood_magic:weak_blood_shard",
        4,
        "blood_magic:master_blood_orb",
        40000,
        30,
        50,
    ),
    craft(
        "blood_magic:demon_blood_shard",
        5,
        "blood_magic:archmages_blood_orb",
        75000,
        50,
        100,
    ),
    craft(
        "blood_magic:crystal_cluster",
        6,
        "blood_magic:transcendent_blood_orb",
        200000,
        100,
        200,
    ),
    fill("blood_magic:weak_blood_orb", 1, 2),
    fill("blood_magic:apprentice_blood_orb", 2, 5),
    fill("blood_magic:magicians_blood_orb", 3, 15),
    fill("blood_magic:master_blood_orb", 4, 25),
    fill("blood_magic:archmages_blood_orb", 5, 50),
    fill("blood_magic:transcendent_blood_orb", 6, 100),
    craft(
        "minecraft:ender_pearl",
        4,
        "blood_magic:teleposition_focus",
        2000,
        10,
        10,
    ),
    craft(
        "blood_magic:teleposition_focus",
        4,
        "blood_magic:enhanced_teleposition_focus",
        10000,
        25,
        15,
    ),
    craft(
        "blood_magic:imbued_slate",
        4,
        "blood_magic:demonic_slate",
        15000,
        20,
        20,
    ),
    craft(
        "blood_magic:demonic_slate",
        5,
        "blood_magic:ethereal_slate",
        30000,
        40,
        100,
    ),
    craft(
        "minecraft:coal_block",
        4,
        "blood_magic:elemental_inscription_tool_dusk",
        2000,
        20,
        10,
    ),
    craft(
        "blood_magic:empty_socket",
        3,
        "blood_magic:filled_socket",
        30000,
        40,
        10,
    ),
    craft(
        "minecraft:obsidian",
        3,
        "blood_magic:elemental_inscription_tool_earth",
        1000,
        5,
        5,
    ),
    craft(
        "minecraft:lapis_block",
        3,
        "blood_magic:elemental_inscription_tool_water",
        1000,
        5,
        5,
    ),
    craft(
        "minecraft:glass",
        2,
        "blood_magic:unbound_crystal",
        1000,
        5,
        5,
    ),
    craft("minecraft:stone", 1, "blood_magic:blank_slate", 1000, 5, 5),
    craft(
        "blood_magic:lava_crystal",
        3,
        "blood_magic:weak_activation_crystal",
        10000,
        20,
        10,
    ),
    craft(
        "minecraft:magma_cream",
        3,
        "blood_magic:elemental_inscription_tool_fire",
        1000,
        5,
        5,
    ),
    craft(
        "minecraft:ghast_tear",
        3,
        "blood_magic:elemental_inscription_tool_air",
        1000,
        5,
        5,
    ),
    craft(
        "blood_magic:reinforced_slate",
        3,
        "blood_magic:imbued_slate",
        5000,
        15,
        10,
    ),
    craft(
        "minecraft:iron_sword",
        2,
        "blood_magic:dagger_of_sacrifice",
        3000,
        5,
        5,
    ),
    craft(
        "minecraft:glass_bottle",
        2,
        "blood_magic:potion_flask",
        2000,
        5,
        5,
    ),
    craft(
        "blood_magic:blank_slate",
        2,
        "blood_magic:reinforced_slate",
        2000,
        5,
        5,
    ),
    craft(
        "minecraft:bucket",
        1,
        "blood_magic:bucket_of_life",
        1000,
        5,
        0,
    ),
    craft(
        "minecraft:glowstone",
        6,
        "blood_magic:elemental_inscription_tool_dawn",
        20000,
        50,
        35,
    ),
];

pub fn row(item: &str, tier: u8) -> Option<&'static Row> {
    ROWS.iter()
        .find(|row| row.input == item && tier >= row.min_tier)
}

pub fn recipe(item: &str, tier: u8) -> Option<Recipe> {
    row(item, tier).map(|row| row.recipe)
}

pub fn result(item: &str, tier: u8) -> Option<(&'static str, u32)> {
    row(item, tier)?.result
}
