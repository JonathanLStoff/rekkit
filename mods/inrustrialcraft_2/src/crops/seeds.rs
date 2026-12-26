//! Seeds (`ItemCropSeed`, `BaseSeed`, `IC2Crops.registerBaseSeeds`) and the cropnalyzer's
//! scan levels, costs and texts (`HandHeldCropnalyzer`, `GuiCropnalyzer`).

use super::cards::{self, Card};
use super::plant::{roll, Rng};
use serde::{Deserialize, Serialize};

/// The crop seed item (`ItemCropSeed`); its NBT is `Seed`.
pub const SEED_ITEM: &str = "inrustrialcraft_2:unknown_seeds";

/// The NBT of a crop seed: the card name (`id`), and the stats and scan level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seed {
    pub card: String,
    pub growth: i32,
    pub gain: i32,
    pub resistance: i32,
    pub scan: i32,
}

/// An item stack as the crops hand it out: a seed carries its `Seed`, anything else none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stack {
    pub item: String,
    pub count: i32,
    pub seed: Option<Seed>,
}

impl Stack {
    /// A stack of a plain item (no seed NBT).
    pub fn plain(item: &str, count: i32) -> Self {
        Self {
            item: item.to_string(),
            count,
            seed: None,
        }
    }
}

/// `BaseSeed` as `IC2Crops.registerBaseSeeds` gives it: the vanilla item that plants a card.
/// The stat order is `size, growth, gain, resistance` (from the constructor and the calls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseSeed {
    pub item: &'static str,
    pub card: &'static str,
    pub size: i32,
    pub growth: i32,
    pub gain: i32,
    pub resistance: i32,
    pub stack_size: i32,
}

/// Every registered base seed.
pub const BASE_SEEDS: &[BaseSeed] = &[
    BaseSeed {
        item: "minecraft:wheat_seeds",
        card: "wheat",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:pumpkin_seeds",
        card: "pumpkin",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:melon_seeds",
        card: "melon",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:nether_wart",
        card: "nether_wart",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "inrustrialcraft_2:terra_wart",
        card: "terra_wart",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "inrustrialcraft_2:coffee_beans",
        card: "coffee",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:sugar_cane",
        card: "reed",
        size: 1,
        growth: 3,
        gain: 0,
        resistance: 2,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:cocoa_beans",
        card: "cocoa",
        size: 1,
        growth: 0,
        gain: 0,
        resistance: 0,
        stack_size: 1,
    },
    // Flower block items; the Java names the red flower block for the rose card.
    BaseSeed {
        item: "minecraft:poppy",
        card: "rose",
        size: 4,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 4,
    },
    BaseSeed {
        item: "minecraft:dandelion",
        card: "dandelion",
        size: 4,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 4,
    },
    BaseSeed {
        item: "minecraft:carrot",
        card: "carrots",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:potato",
        card: "potato",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
];

/// The base seed for this item, if any.
pub fn base_seed(item: &str) -> Option<&'static BaseSeed> {
    BASE_SEEDS.iter().find(|b| b.item == item)
}

/// `generateSeeds`: the vanilla seed when the stats are all 1 or less (`low_seed`), else a crop seed.
pub fn seed_drop(
    card: &Card,
    growth: i32,
    gain: i32,
    resistance: i32,
    scan: i32,
    rng: Rng<'_>,
) -> Stack {
    if let Some((item, lo, hi)) = card.low_seed {
        if gain <= 1 && growth <= 1 && resistance <= 1 {
            let count = if hi > lo {
                lo + roll(rng, (hi - lo + 1) as u32)
            } else {
                lo
            };
            return Stack::plain(item, count);
        }
    }
    Stack {
        item: SEED_ITEM.to_string(),
        count: 1,
        seed: Some(Seed {
            card: card.name.to_string(),
            growth,
            gain,
            resistance,
            scan,
        }),
    }
}

/// The lang key of a seed's name (`ItemCropSeed.d`).
pub fn name_key(seed: Option<&Seed>) -> String {
    match seed {
        None => "item.cropSeedUn".to_string(),
        Some(s) if s.scan == 0 => "item.cropSeedUn".to_string(),
        Some(s) if s.scan < 0 => "item.cropSeedInvalid".to_string(),
        Some(s) => match cards::card(&s.card) {
            Some(c) => format!("item.cropSeed{}", c.id),
            None => "item.cropSeedInvalid".to_string(),
        },
    }
}

/// The tooltip (`ItemCropSeed`, from scan 4): growth, gain and resistance.
pub fn tooltip(seed: &Seed) -> Vec<String> {
    if seed.scan < 4 {
        return Vec::new();
    }
    vec![
        format!("Gr {}", seed.growth),
        format!("Ga {}", seed.gain),
        format!("Re {}", seed.resistance),
    ]
}

/// The energy one scan step at `level` costs (`energyForLevel`); `None` at level 4, where the seed only moves.
pub fn scan_charge(level: i32) -> Option<i32> {
    match level {
        4 => None,
        1 => Some(90),
        2 => Some(900),
        3 => Some(9000),
        _ => Some(10),
    }
}

const ROMAN: [&str; 16] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV",
    "XVI",
];

/// `getSeedTier`: the tier as a Roman numeral, `"0"` outside 1-16.
pub fn tier_text(tier: i32) -> &'static str {
    if (1..=16).contains(&tier) {
        ROMAN[(tier - 1) as usize]
    } else {
        "0"
    }
}

/// `TileEntityCrop.getScanned()`: `None` (shown as "Unknown Crop") for an empty spot or scan 0.
pub fn scanned_text(
    card: Option<&Card>,
    growth: i32,
    gain: i32,
    resistance: i32,
    scan: i32,
) -> Option<String> {
    let card = card?;
    if scan <= 0 {
        return None;
    }
    Some(if scan >= 4 {
        format!(
            "{} - Gr: {} Ga: {} Re: {}",
            card.title, growth, gain, resistance
        )
    } else {
        card.title.to_string()
    })
}

/// The cropnalyzer's fixed labels (`GuiCropnalyzer`).
pub const LABELS: [&str; 6] = [
    "UNKNOWN",
    "Tier: ",
    "Discovered by:",
    "Growth:",
    "Gain:",
    "Resis.:",
];
