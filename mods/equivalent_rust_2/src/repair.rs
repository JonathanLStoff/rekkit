//! Repair recipes (one covalence dust per repair count) and the Klein star merge in crafting.

const LOW: &str = "equivalent_rust_2:low_covalence_dust";
const MEDIUM: &str = "equivalent_rust_2:medium_covalence_dust";
const HIGH: &str = "equivalent_rust_2:high_covalence_dust";

/// The covalence dust that repairs one damaged item and how many of it: the 49 repair recipes.
pub fn repair(id: &str) -> Option<(&'static str, u32)> {
    Some(match id {
        "minecraft:leather_chestplate" => (LOW, 8),
        "minecraft:leather_boots" => (LOW, 4),
        "minecraft:leather_leggings" => (LOW, 7),
        "minecraft:leather_helmet" => (LOW, 5),
        "minecraft:fishing_rod" => (LOW, 1),
        "minecraft:bow" => (LOW, 3),
        "minecraft:wooden_shovel" => (LOW, 1),
        "minecraft:wooden_sword" => (LOW, 1),
        "minecraft:wooden_hoe" => (LOW, 1),
        "minecraft:wooden_axe" => (LOW, 1),
        "minecraft:wooden_pickaxe" => (LOW, 1),
        "minecraft:chainmail_chestplate" => (LOW, 8),
        "minecraft:chainmail_boots" => (LOW, 4),
        "minecraft:chainmail_leggings" => (LOW, 7),
        "minecraft:chainmail_helmet" => (LOW, 5),
        "minecraft:stone_shovel" => (LOW, 1),
        "minecraft:stone_sword" => (LOW, 2),
        "minecraft:stone_hoe" => (LOW, 2),
        "minecraft:stone_axe" => (LOW, 3),
        "minecraft:stone_pickaxe" => (LOW, 3),
        "minecraft:iron_chestplate" => (MEDIUM, 8),
        "minecraft:iron_boots" => (MEDIUM, 4),
        "minecraft:iron_leggings" => (MEDIUM, 7),
        "minecraft:iron_helmet" => (MEDIUM, 5),
        "minecraft:shears" => (MEDIUM, 1),
        "minecraft:flint_and_steel" => (MEDIUM, 1),
        "minecraft:iron_shovel" => (MEDIUM, 1),
        "minecraft:iron_sword" => (MEDIUM, 2),
        "minecraft:iron_hoe" => (MEDIUM, 2),
        "minecraft:iron_axe" => (MEDIUM, 3),
        "minecraft:iron_pickaxe" => (MEDIUM, 3),
        "minecraft:golden_chestplate" => (MEDIUM, 8),
        "minecraft:golden_boots" => (MEDIUM, 4),
        "minecraft:golden_leggings" => (MEDIUM, 7),
        "minecraft:golden_helmet" => (MEDIUM, 5),
        "minecraft:golden_shovel" => (MEDIUM, 1),
        "minecraft:golden_sword" => (MEDIUM, 1),
        "minecraft:golden_hoe" => (MEDIUM, 1),
        "minecraft:golden_axe" => (MEDIUM, 1),
        "minecraft:golden_pickaxe" => (MEDIUM, 1),
        "minecraft:diamond_chestplate" => (HIGH, 8),
        "minecraft:diamond_boots" => (HIGH, 4),
        "minecraft:diamond_leggings" => (HIGH, 7),
        "minecraft:diamond_helmet" => (HIGH, 5),
        "minecraft:diamond_shovel" => (HIGH, 1),
        "minecraft:diamond_sword" => (HIGH, 2),
        "minecraft:diamond_hoe" => (HIGH, 2),
        "minecraft:diamond_axe" => (HIGH, 3),
        "minecraft:diamond_pickaxe" => (HIGH, 3),
        _ => return None,
    })
}

/// The points of a merged Klein star: the sum of the stars' points, counting only those above 0. No cap.
pub fn merged_points(stars: impl Iterator<Item = i32>) -> i32 {
    stars
        .filter(|points| *points > 0)
        .fold(0, i32::saturating_add)
}
