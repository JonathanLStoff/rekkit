//! The quartz grind stone and its crank (`AppEng#postInit`, `TileGrinder`, `TilePhantom`).

/// Ticks a crank turns for one click; then the stone has turned once.
pub const TURN: u8 = 20;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    pub input: &'static str,
    pub needs: i64,
    pub output: &'static str,
    pub gives: i64,
    pub turns: u32,
}

const fn one(input: &'static str, output: &'static str, gives: i64, turns: u32) -> Recipe {
    Recipe {
        input,
        needs: 1,
        output,
        gives,
        turns,
    }
}

pub const RECIPES: [Recipe; 15] = [
    one(
        "minecraft:gold_ingot",
        "applied_energistics:gold_dust",
        1,
        4,
    ),
    one(
        "minecraft:iron_ingot",
        "applied_energistics:iron_dust",
        1,
        4,
    ),
    one("minecraft:gold_ore", "applied_energistics:gold_dust", 2, 8),
    one("minecraft:iron_ore", "applied_energistics:iron_dust", 2, 8),
    one(
        "applied_energistics:quartz_crystal",
        "applied_energistics:quartz_dust",
        4,
        8,
    ),
    one("minecraft:stone", "minecraft:cobblestone", 1, 1),
    one("minecraft:cobblestone", "minecraft:sand", 1, 8),
    one("minecraft:sandstone", "minecraft:sand", 1, 4),
    one("minecraft:glass", "minecraft:sand", 1, 4),
    one("minecraft:blaze_rod", "minecraft:blaze_powder", 4, 8),
    one("minecraft:glowstone", "minecraft:glowstone_dust", 4, 8),
    one("minecraft:gravel", "minecraft:flint", 1, 2),
    one("minecraft:bone", "minecraft:bone_meal", 6, 4),
    Recipe {
        input: "minecraft:wheat",
        needs: 2,
        output: "applied_energistics:flour",
        gives: 1,
        turns: 3,
    },
    one(
        "applied_energistics:quartz_ore",
        "applied_energistics:quartz_dust",
        10,
        8,
    ),
];

pub fn recipe(input: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.input == input)
}
