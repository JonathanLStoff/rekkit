//! Which blocks each kind of flowers takes, and how bees plant them (`FlowerRegistry`).

use super::World;
use crate::genetics::below;
use rekkit_core::util::XorShift64;

const MUSHROOMS: &[&str] = &["minecraft:brown_mushroom", "minecraft:red_mushroom"];
const CACTI: &[&str] = &["minecraft:cactus"];

/// What `flowersVanilla` and `flowersSnow` plant, each as likely as the next.
const PLANTED: &[&str] = &[
    "minecraft:poppy",
    "minecraft:blue_orchid",
    "minecraft:allium",
    "minecraft:azure_bluet",
    "minecraft:red_tulip",
    "minecraft:orange_tulip",
    "minecraft:white_tulip",
    "minecraft:pink_tulip",
    "minecraft:oxeye_daisy",
    "minecraft:dandelion",
];

/// Accepted like the planted ones, but never planted.
const TALL: &[&str] = &[
    "minecraft:sunflower",
    "minecraft:lilac",
    "minecraft:rose_bush",
    "minecraft:peony",
];

pub fn accepts(kind: &str, block: &str) -> bool {
    // A flower pot counts as what is in it.
    if let Some(held) = block.strip_prefix("minecraft:potted_") {
        let is_held = |id: &&str| id.strip_prefix("minecraft:") == Some(held);
        let pots: &[&str] = match kind {
            "flowersVanilla" | "flowersSnow" => PLANTED,
            "flowersMushrooms" => MUSHROOMS,
            "flowersCacti" => CACTI,
            "flowersJungle" => &["minecraft:fern"],
            _ => &[],
        };
        return pots.iter().any(is_held);
    }
    match kind {
        "flowersVanilla" | "flowersSnow" => PLANTED.contains(&block) || TALL.contains(&block),
        "flowersMushrooms" => MUSHROOMS.contains(&block),
        "flowersCacti" => CACTI.contains(&block),
        "flowersNether" => block == "minecraft:nether_wart",
        "flowersEnd" => block == "minecraft:dragon_egg",
        "flowersJungle" => matches!(
            block,
            "minecraft:vine" | "minecraft:short_grass" | "minecraft:fern"
        ),
        "flowersWheat" => block == "minecraft:wheat",
        "flowersGourd" => matches!(
            block,
            "minecraft:pumpkin_stem"
                | "minecraft:melon_stem"
                | "minecraft:attached_pumpkin_stem"
                | "minecraft:attached_melon_stem"
        ),
        _ => false,
    }
}

pub fn title(kind: &str) -> &'static str {
    match kind {
        "flowersVanilla" => "Flowers",
        "flowersNether" => "Nether",
        "flowersCacti" => "Cacti",
        "flowersMushrooms" => "Mushroom",
        "flowersEnd" => "End",
        "flowersJungle" => "Jungle",
        "flowersSnow" => "Snow",
        "flowersWheat" => "Wheat",
        "flowersGourd" => "Gourds",
        _ => "",
    }
}

fn dirt_below(world: &dyn World, [x, y, z]: [i32; 3]) -> bool {
    matches!(
        world.block([x, y - 1, z]).as_str(),
        "minecraft:dirt" | "minecraft:coarse_dirt" | "minecraft:podzol" | "minecraft:grass_block"
    )
}

fn pick(from: &[&'static str], rng: &mut XorShift64) -> &'static str {
    from[below(rng, from.len() as i32) as usize]
}

/// Grows one flower of `kind` at `pos`, by the first of the kind's growth rules that can.
pub fn plant(world: &mut dyn World, kind: &str, pos: [i32; 3], rng: &mut XorShift64) -> bool {
    if kind == "flowersEnd" {
        return true;
    }
    let block = world.block(pos);
    let air = matches!(
        block.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    );
    let pot = block == "minecraft:flower_pot";
    let new = match kind {
        "flowersVanilla" | "flowersSnow" => {
            let snowed = kind == "flowersSnow" && block == "minecraft:snow_block";
            if (air || snowed) && dirt_below(world, pos) {
                pick(PLANTED, rng)
            } else if pot {
                pick(
                    &["minecraft:potted_poppy", "minecraft:potted_dandelion"],
                    rng,
                )
            } else {
                return false;
            }
        }
        "flowersMushrooms" if pot => pick(
            &[
                "minecraft:potted_red_mushroom",
                "minecraft:potted_brown_mushroom",
            ],
            rng,
        ),
        "flowersMushrooms" => {
            let [x, y, z] = pos;
            if !air || world.block([x, y - 1, z]) != "minecraft:mycelium" {
                return false;
            }
            pick(MUSHROOMS, rng)
        }
        "flowersCacti" if pot => pick(
            &["minecraft:potted_cactus", "minecraft:potted_dead_bush"],
            rng,
        ),
        "flowersJungle" if pot => "minecraft:potted_jungle_sapling",
        // shortcut: a hurried tick grows the crop, not the original's one or two stages.
        "flowersWheat" => return block == "minecraft:wheat" && world.hurry(pos),
        "flowersGourd" => {
            let stem = matches!(
                block.as_str(),
                "minecraft:melon_stem" | "minecraft:pumpkin_stem"
            );
            return stem && world.hurry(pos);
        }
        _ => return false,
    };
    world.set_block(pos, new)
}
