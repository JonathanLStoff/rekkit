//! Backpacks: slot counts, what each takes and the four modes.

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

/// `BackpackMode`, in the order a sneaking right click goes through.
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
            Self::Locked => Some("Locked"),
            Self::Receive => Some("Receiving"),
            Self::Resupply => Some("Resupply"),
        }
    }
}

/// The definition of a backpack item, none for any other item.
pub fn kind(item: &str) -> Option<&'static str> {
    let name = item.strip_prefix("forestry:")?;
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

/// Whether the backpack `bag` takes `item`; `tagged` answers for `item`'s tags.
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
            "forestry:butterfly_ge" | "forestry:serum_ge" | "forestry:caterpillar_ge"
        ),
        _ => {
            let (items, tags) = list(definition);
            items
                .split_whitespace()
                .any(|name| match name.strip_prefix(':') {
                    Some(ours) => item.strip_prefix("forestry:") == Some(ours),
                    None => item.strip_prefix("minecraft:") == Some(name),
                })
                || tags.iter().any(|tag| tagged(tag))
        }
    }
}

/// `setDefaultsForConfig`: vanilla names (ours start with a colon), then the oredict names as tags.
/// The adventurer's list is empty until a config fills it, as in the original.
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
             vine pumpkin melon golden_apple nether_wart pumpkin_seeds melon_seeds",
            &[
                "minecraft:logs",
                "c:rods/wooden",
                "minecraft:saplings",
                "minecraft:leaves",
                "c:crops",
                "c:seeds",
            ],
        ),
        "hunter" => (
            "feather gunpowder blaze_powder blaze_rod bone string rotten_flesh ghast_tear
             gold_nugget arrow porkchop cooked_porkchop beef cooked_beef chicken cooked_chicken
             leather egg ender_pearl spider_eye fermented_spider_eye slime_ball ink_sac hay_block
             ender_eye magma_cream glistering_melon_slice cod salmon tropical_fish pufferfish
             cooked_cod cooked_salmon lead fishing_rod name_tag saddle diamond_horse_armor
             golden_horse_armor iron_horse_armor",
            &["minecraft:wool"],
        ),
        "builder" => (
            "torch redstone_torch redstone_lamp stone_bricks mossy_stone_bricks
             cracked_stone_bricks chiseled_stone_bricks chiseled_sandstone cut_sandstone bricks
             clay terracotta packed_ice nether_bricks crafting_table furnace lever dispenser
             dropper ladder iron_bars quartz_block chiseled_quartz_block quartz_pillar oak_sign
             item_frame :candle :candle_stump",
            &[
                "c:stones",
                "minecraft:planks",
                "minecraft:wooden_stairs",
                "minecraft:wooden_slabs",
                "minecraft:wooden_fences",
                "c:glass_blocks",
                "c:glass_panes",
                "c:storage_blocks",
                "minecraft:terracotta",
            ],
        ),
        _ => ("", &[]),
    }
}
