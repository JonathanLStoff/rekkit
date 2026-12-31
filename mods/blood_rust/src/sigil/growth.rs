pub fn crop(block: &str) -> Option<(&'static str, &'static str)> {
    Some(match block {
        "minecraft:wheat" => ("7", "minecraft:wheat_seeds"),
        "minecraft:carrots" => ("7", "minecraft:carrot"),
        "minecraft:potatoes" => ("7", "minecraft:potato"),
        "minecraft:beetroots" => ("3", "minecraft:beetroot_seeds"),
        "minecraft:nether_wart" => ("3", "minecraft:nether_wart"),
        _ => return None,
    })
}

pub fn broken_over(block: &str) -> Option<i32> {
    match block {
        "minecraft:melon" | "minecraft:pumpkin" => Some(0),
        "minecraft:cactus" | "minecraft:sugar_cane" => Some(2),
        _ => None,
    }
}
