use crate::bees::Caste;

const KINDS: [&str; 8] = [
    "miner",
    "digger",
    "forester",
    "hunter",
    "adventurer",
    "builder",
    "apiarist",
    "lepidopterist",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Neutral,
    Locked,
    Receive,
    Resupply,
}

impl Mode {
    pub fn of(name: Option<&str>) -> Self {
        match name {
            Some("locked") => Self::Locked,
            Some("receive") => Self::Receive,
            Some("resupply") => Self::Resupply,
            _ => Self::Neutral,
        }
    }

    pub fn name(self) -> Option<&'static str> {
        match self {
            Self::Neutral => None,
            Self::Locked => Some("locked"),
            Self::Receive => Some("receive"),
            Self::Resupply => Some("resupply"),
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Neutral => Self::Locked,
            Self::Locked => Self::Receive,
            Self::Receive => Self::Resupply,
            Self::Resupply => Self::Neutral,
        }
    }

    pub fn tooltip(self) -> Option<&'static str> {
        match self {
            Self::Neutral => None,
            Self::Locked => Some("(LOCKED)"),
            Self::Receive => Some("(RECEIVING)"),
            Self::Resupply => Some("(RESUPPLY)"),
        }
    }
}

pub fn kind(item: &str) -> Option<&'static str> {
    let name = item.strip_prefix("forustry:")?;
    let name = name
        .strip_suffix("_t2")
        .unwrap_or(name)
        .strip_suffix("_bag")?;
    KINDS.into_iter().find(|kind| *kind == name)
}

pub fn slots(item: &str) -> Option<usize> {
    Some(match kind(item)? {
        "apiarist" | "lepidopterist" => 125,
        _ if item.ends_with("_t2") => 45,
        _ => 15,
    })
}

pub fn accepts(bag: &str, item: &str, tagged: &dyn Fn(&str) -> bool) -> bool {
    let Some(definition) = kind(bag) else {
        return false;
    };
    if kind(item).is_some() {
        return false;
    }
    match definition {
        "apiarist" => Caste::of(item).is_some(),
        "lepidopterist" => matches!(
            item,
            "forustry:butterfly_ge" | "forustry:serum_ge" | "forustry:caterpillar_ge"
        ),
        _ => {
            let (items, tags) = list(definition);
            items
                .split_whitespace()
                .any(|name| match name.strip_prefix(':') {
                    Some(ours) => item.strip_prefix("forustry:") == Some(ours),
                    None => item.strip_prefix("minecraft:") == Some(name),
                })
                || tags.iter().any(|tag| tagged(tag))
        }
    }
}

fn list(definition: &str) -> (&'static str, &'static [&'static str]) {
    match definition {
        "miner" => (
            "obsidian coal_ore deepslate_coal_ore coal :bronze_pickaxe :kit_pickaxe
             :broken_bronze_pickaxe",
            &["c:ores", "c:dusts", "c:gems", "c:ingots", "c:nuggets"],
        ),
        "digger" => (
            "dirt coarse_dirt podzol gravel flint netherrack sandstone clay_ball soul_sand
             :bronze_shovel :kit_shovel :broken_bronze_shovel",
            &["c:cobblestones", "c:stones", "c:sands"],
        ),
        "forester" => (
            "red_mushroom brown_mushroom poppy blue_orchid allium azure_bluet red_tulip
             orange_tulip white_tulip pink_tulip oxeye_daisy dandelion cactus short_grass fern
             vine pumpkin melon golden_apple nether_wart pumpkin_seeds melon_seeds
             grass_block dead_bush lily_pad sunflower lilac rose_bush peony tall_grass large_fern
             :fruit_cherry :fruit_walnut :fruit_chestnut :fruit_lemon :fruit_plum :fruit_dates
             :fruit_papaya",
            &[
                "minecraft:logs",
                "c:rods/wooden",
                "minecraft:saplings",
                "forustry:saplings",
                "minecraft:leaves",
                "c:crops",
                "c:seeds",
            ],
        ),
        "hunter" => (
            "feather gunpowder blaze_powder blaze_rod bone string rotten_flesh ghast_tear
             gold_nugget arrow porkchop cooked_porkchop beef cooked_beef chicken cooked_chicken
             leather egg ender_pearl spider_eye fermented_spider_eye slime_ball ink_sac hay_block
             ender_eye magma_cream glistering_melon_slice cod
             cooked_cod lead fishing_rod name_tag saddle diamond_horse_armor
             golden_horse_armor iron_horse_armor",
            &["minecraft:wool"],
        ),
        "builder" => (
            "torch redstone_torch redstone_lamp stone_bricks mossy_stone_bricks
             cracked_stone_bricks chiseled_stone_bricks chiseled_sandstone cut_sandstone bricks
             clay terracotta packed_ice nether_bricks crafting_table furnace lever dispenser
             dropper ladder iron_bars quartz_block chiseled_quartz_block quartz_pillar oak_sign
             item_frame :candle :candle_stump stone_pressure_plate polished_blackstone_pressure_plate
             light_weighted_pressure_plate heavy_weighted_pressure_plate",
            &[
                "c:stones",
                "minecraft:planks",
                "minecraft:stairs",
                "minecraft:slabs",
                "minecraft:fences",
                "minecraft:fence_gates",
                "minecraft:walls",
                "minecraft:buttons",
                "minecraft:doors",
                "minecraft:trapdoors",
                "minecraft:wooden_pressure_plates",
                "c:chests/wooden",
                "c:glass_blocks",
                "c:glass_panes",
                "c:storage_blocks",
                "minecraft:terracotta",
            ],
        ),
        _ => ("", &[]),
    }
}
