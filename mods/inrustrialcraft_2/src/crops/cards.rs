//! The crop cards: `IC2Crops.registerCrops` (ids 0-21) and the `ic2/core/block/crop/*.java`
//! classes. Each card is one row of `CARDS`; the rules a row cannot hold are a `Rule`.

use super::plant::{roll, Rng};

/// Blocks the Java compares with (`amq.y`, `amq.x`, `amq.aD`, `amq.bf`, `amq.aX`, `amq.K`, `amq.J`).
/// The ids are read from the block names and are not checked against the game.
pub const DIRT: &str = "minecraft:dirt";
pub const GRASS: &str = "minecraft:grass_block";
pub const FARMLAND: &str = "minecraft:farmland";
pub const SOUL_SAND: &str = "minecraft:soul_sand";
pub const TERRA_BLOCK: &str = "minecraft:snow";
const IRON_BLOCK: &str = "minecraft:iron_block";
const GOLD_BLOCK: &str = "minecraft:gold_block";

/// The `canGrow` shape of a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grow {
    /// Grows at `size < below`.
    pub below: i32,
    /// At `size == below` it grows only over this block (ferru, aurelia).
    pub floor: Option<&'static str>,
    pub light_min: i32,
    pub light_max: i32,
    /// Least nutrient environment.
    pub nutrients: i32,
    /// This size grows whatever the environment says (venomilia at 5); -1 for none.
    pub always_at: i32,
}

const GROW: Grow = Grow {
    below: 0,
    floor: None,
    light_min: 0,
    light_max: 15,
    nutrients: 0,
    always_at: -1,
};

/// The special rules of a card, named after the Java class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    None,
    /// `CropWeed`: left click resets the crop; collision does nothing.
    Weed,
    /// `CropMelon`: a third melon block, else 2-5 melon slices.
    Melon,
    /// `CropReed`: sugar cane, size - 1; collision does nothing.
    Reed,
    /// `CropStickreed`: sugar cane up to size 3, else resin; collision does nothing.
    Stickreed,
    /// `CropCoffee`: no bean at size 4.
    Coffee,
    /// `CropVenomilia`: stings at size 5.
    Venomilia,
    /// `CropRedWheat`: wheat or redstone on a coin.
    Redwheat,
    /// `CropPotato`: 1 in 50 a poisonous potato.
    Potato,
    /// `CropNetherWart`: half growth on soul sand; turns into terra wart on the terra block.
    NetherWart,
    /// `CropTerraWart`: the mirror of the nether wart.
    TerraWart,
}

/// One crop card. `stats` is the Java `stat(0..4)`; what each index means is not traced.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Card {
    /// The crop id (the slot in `cropCardList`).
    pub id: i32,
    /// The card name, used as the id everywhere else.
    pub name: &'static str,
    /// `name()`, shown by the cropnalyzer.
    pub title: &'static str,
    /// `discoveredBy()`; empty where the Java names none.
    pub discovered_by: &'static str,
    pub tier: i32,
    pub stats: [i32; 5],
    pub attributes: &'static [&'static str],
    pub grow: Grow,
    /// `canBeHarvested`: size >= this.
    pub harvest_min: i32,
    /// `getSizeAfterHarvest`; -1 for the stickreed rule.
    pub after_harvest: i32,
    /// `growthDuration` by size (the last entry repeats); empty for `tier * 200`.
    pub duration: &'static [i32],
    /// `getSpriteIndex` by size (the last entry repeats).
    pub sprite: &'static [i32],
    /// The plain drop (`getGain`) as item and count; the rules override it.
    pub gain: Option<(&'static str, i32)>,
    /// `dropGainChance` is 0.95^tier times this, unless `gain_fixed` is set.
    pub gain_scale: f32,
    pub gain_fixed: f32,
    /// `weightInfluences` multipliers for humidity, nutrients, air, in tenths.
    pub weight: [i32; 3],
    pub rule: Rule,
    /// Vanilla seed item, count range, given when the stats are all 1 or less.
    pub low_seed: Option<(&'static str, i32, i32)>,
}

const DEFAULT: Card = Card {
    id: 0,
    name: "",
    title: "",
    discovered_by: "",
    tier: 0,
    stats: [0; 5],
    attributes: &[],
    grow: GROW,
    harvest_min: i32::MAX,
    after_harvest: 1,
    duration: &[],
    sprite: &[],
    gain: None,
    gain_scale: 1.0,
    gain_fixed: 0.0,
    weight: [10, 10, 10],
    rule: Rule::None,
    low_seed: None,
};

/// Every card, by id (the ids are the Java `registerCrops` slots).
pub const CARDS: &[Card] = &[
    Card {
        id: 0,
        name: "weed",
        title: "Weed",
        stats: [0, 0, 1, 0, 5],
        attributes: &["Weed", "Bad"],
        grow: Grow { below: 3, ..GROW },
        duration: &[300],
        sprite: &[8, 9, 10, 11, 12, 13, 14, 15],
        rule: Rule::Weed,
        ..DEFAULT
    },
    Card {
        id: 1,
        name: "wheat",
        title: "Wheat",
        tier: 1,
        stats: [0, 4, 0, 0, 2],
        attributes: &["Yellow", "Food", "Wheat"],
        grow: Grow {
            below: 7,
            light_min: 9,
            ..GROW
        },
        harvest_min: 7,
        after_harvest: 2,
        sprite: &[1, 2, 3, 4, 5, 6, 7, 8],
        gain: Some(("minecraft:wheat", 1)),
        low_seed: Some(("minecraft:wheat_seeds", 1, 1)),
        ..DEFAULT
    },
    Card {
        id: 2,
        name: "pumpkin",
        title: "Pumpkin",
        discovered_by: "Notch",
        tier: 1,
        stats: [0, 1, 0, 3, 1],
        attributes: &["Orange", "Decoration", "Stem"],
        grow: Grow { below: 4, ..GROW },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[200, 200, 200, 600],
        sprite: &[15, 16, 17, 18, 19],
        gain: Some(("minecraft:pumpkin", 1)),
        weight: [11, 9, 10],
        low_seed: Some(("minecraft:pumpkin_seeds", 1, 3)),
        ..DEFAULT
    },
    Card {
        id: 3,
        name: "melon",
        title: "Melon",
        discovered_by: "Chao",
        tier: 2,
        stats: [0, 4, 0, 2, 0],
        attributes: &["Green", "Food", "Stem"],
        grow: Grow { below: 4, ..GROW },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[250, 250, 250, 700],
        sprite: &[15, 16, 17, 18, 20],
        rule: Rule::Melon,
        weight: [11, 9, 10],
        low_seed: Some(("minecraft:melon_seeds", 1, 2)),
        ..DEFAULT
    },
    Card {
        id: 4,
        name: "dandelion",
        title: "Dandelion",
        discovered_by: "Notch",
        tier: 2,
        stats: [1, 1, 0, 5, 1],
        attributes: &["Yellow", "Flower"],
        grow: Grow {
            below: 4,
            light_min: 12,
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[400, 400, 400, 600],
        sprite: &[11, 12, 13, 14, 15],
        gain: Some(("minecraft:yellow_dye", 1)),
        ..DEFAULT
    },
    Card {
        id: 5,
        name: "rose",
        title: "Rose",
        discovered_by: "Notch",
        tier: 2,
        stats: [1, 1, 0, 5, 1],
        attributes: &["Red", "Flower", "Rose"],
        grow: Grow {
            below: 4,
            light_min: 12,
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[400, 400, 400, 600],
        sprite: &[11, 12, 13, 14, 21],
        gain: Some(("minecraft:red_dye", 1)),
        ..DEFAULT
    },
    Card {
        id: 6,
        name: "blackthorn",
        title: "Blackthorn",
        discovered_by: "Alblaka",
        tier: 2,
        stats: [1, 1, 0, 5, 1],
        attributes: &["Black", "Flower", "Rose"],
        grow: Grow {
            below: 4,
            light_min: 12,
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[400, 400, 400, 600],
        sprite: &[11, 12, 13, 14, 22],
        gain: Some(("minecraft:black_dye", 1)),
        ..DEFAULT
    },
    Card {
        id: 7,
        name: "tulip",
        title: "Tulip",
        discovered_by: "Alblaka",
        tier: 2,
        stats: [1, 1, 0, 5, 1],
        attributes: &["Purple", "Flower", "Tulip"],
        grow: Grow {
            below: 4,
            light_min: 12,
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[400, 400, 400, 600],
        sprite: &[11, 12, 13, 14, 23],
        gain: Some(("minecraft:purple_dye", 1)),
        ..DEFAULT
    },
    Card {
        id: 8,
        name: "cyazint",
        title: "Cyazint",
        discovered_by: "Alblaka",
        tier: 2,
        stats: [1, 1, 0, 5, 1],
        attributes: &["Blue", "Flower"],
        grow: Grow {
            below: 4,
            light_min: 12,
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[400, 400, 400, 600],
        sprite: &[11, 12, 13, 14, 24],
        gain: Some(("minecraft:cyan_dye", 1)),
        ..DEFAULT
    },
    Card {
        id: 9,
        name: "venomilia",
        title: "Venomilia",
        tier: 3,
        stats: [3, 1, 3, 3, 3],
        attributes: &["Purple", "Flower", "Tulip", "Poison"],
        grow: Grow {
            below: 5,
            light_min: 12,
            always_at: 5,
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[400, 400, 600, 600, 600, 600],
        sprite: &[11, 12, 13, 14, 23, 25],
        rule: Rule::Venomilia,
        ..DEFAULT
    },
    Card {
        id: 10,
        name: "reed",
        title: "Reed",
        tier: 2,
        stats: [0, 0, 1, 0, 2],
        attributes: &["Reed"],
        grow: Grow { below: 3, ..GROW },
        harvest_min: 2,
        after_harvest: 1,
        duration: &[200],
        sprite: &[27, 28, 29, 30],
        rule: Rule::Reed,
        weight: [12, 10, 8],
        ..DEFAULT
    },
    Card {
        id: 11,
        name: "stickreed",
        title: "Stickreed",
        tier: 4,
        stats: [2, 0, 1, 0, 1],
        attributes: &["Reed", "Resin"],
        grow: Grow { below: 4, ..GROW },
        harvest_min: 2,
        after_harvest: -1,
        duration: &[100, 100, 100, 100, 400],
        sprite: &[27, 28, 29, 30, 31],
        rule: Rule::Stickreed,
        weight: [12, 10, 8],
        ..DEFAULT
    },
    Card {
        id: 12,
        name: "cocoa",
        title: "Cocoa",
        discovered_by: "Notch",
        tier: 3,
        stats: [1, 3, 0, 4, 0],
        attributes: &["Brown", "Food", "Stem"],
        grow: Grow {
            below: 4,
            nutrients: 3,
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[400, 400, 400, 900],
        sprite: &[15, 16, 17, 18, 26],
        gain: Some(("minecraft:cocoa_beans", 1)),
        weight: [8, 13, 9],
        ..DEFAULT
    },
    Card {
        id: 13,
        name: "ferru",
        title: "Ferru",
        tier: 6,
        stats: [2, 0, 0, 1, 0],
        attributes: &["Gray", "Leaves", "Metal"],
        grow: Grow {
            below: 3,
            floor: Some(IRON_BLOCK),
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 2,
        duration: &[800, 800, 800, 2000],
        sprite: &[31, 32, 33, 34, 35],
        gain: Some(("inrustrialcraft_2:small_pile_of_iron_dust", 1)),
        gain_scale: 0.5,
        ..DEFAULT
    },
    Card {
        id: 14,
        name: "aurelia",
        title: "Aurelia",
        tier: 8,
        stats: [2, 0, 0, 2, 0],
        attributes: &["Gold", "Leaves", "Metal"],
        grow: Grow {
            below: 3,
            floor: Some(GOLD_BLOCK),
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 2,
        duration: &[1000, 1000, 1000, 2200],
        sprite: &[31, 32, 33, 34, 36],
        gain: Some(("minecraft:gold_nugget", 1)),
        ..DEFAULT
    },
    Card {
        id: 15,
        name: "redwheat",
        title: "Redwheat",
        discovered_by: "raa1337",
        tier: 6,
        stats: [3, 0, 0, 2, 0],
        attributes: &["Red", "Redstone", "Wheat"],
        grow: Grow {
            below: 7,
            light_min: 5,
            light_max: 10,
            ..GROW
        },
        harvest_min: 7,
        after_harvest: 2,
        duration: &[600],
        sprite: &[1, 2, 3, 4, 5, 6, 7, 27],
        gain_fixed: 0.5,
        rule: Rule::Redwheat,
        ..DEFAULT
    },
    Card {
        id: 16,
        name: "nether_wart",
        title: "Nether Wart",
        discovered_by: "Notch",
        tier: 5,
        stats: [4, 2, 0, 2, 1],
        attributes: &["Red", "Nether", "Ingredient", "Soulsand"],
        grow: Grow { below: 3, ..GROW },
        harvest_min: 3,
        after_harvest: 1,
        sprite: &[36, 37, 38, 39],
        gain: Some(("minecraft:nether_wart", 1)),
        gain_fixed: 2.0,
        rule: Rule::NetherWart,
        ..DEFAULT
    },
    Card {
        id: 17,
        name: "terra_wart",
        title: "Terra Wart",
        tier: 5,
        stats: [2, 4, 0, 3, 0],
        attributes: &["Blue", "Aether", "Consumable", "Snow"],
        grow: Grow { below: 3, ..GROW },
        harvest_min: 3,
        after_harvest: 1,
        sprite: &[38, 37, 40, 41],
        gain: Some(("inrustrialcraft_2:terra_wart", 1)),
        gain_fixed: 0.8,
        rule: Rule::TerraWart,
        ..DEFAULT
    },
    Card {
        id: 18,
        name: "coffee",
        title: "Coffee",
        discovered_by: "Snoochy",
        tier: 7,
        stats: [1, 4, 1, 2, 0],
        attributes: &["Leaves", "Ingrident", "Beans"],
        grow: Grow {
            below: 5,
            light_min: 9,
            ..GROW
        },
        harvest_min: 4,
        after_harvest: 3,
        duration: &[1400, 1400, 1400, 700, 2100],
        sprite: &[31, 32, 33, 34, 42, 43],
        weight: [4, 14, 12],
        rule: Rule::Coffee,
        ..DEFAULT
    },
    Card {
        id: 19,
        name: "hops",
        title: "Hops",
        tier: 5,
        stats: [2, 2, 0, 1, 1],
        attributes: &["Green", "Ingredient", "Wheat"],
        grow: Grow {
            below: 7,
            light_min: 9,
            ..GROW
        },
        harvest_min: 7,
        after_harvest: 3,
        duration: &[600],
        sprite: &[1, 2, 3, 4, 5, 44, 45, 46],
        gain: Some(("inrustrialcraft_2:hops", 1)),
        ..DEFAULT
    },
    Card {
        id: 20,
        name: "carrots",
        title: "Carrots",
        tier: 2,
        stats: [0, 4, 0, 0, 2],
        attributes: &["Orange", "Food", "Carrots"],
        grow: Grow {
            below: 3,
            light_min: 9,
            ..GROW
        },
        harvest_min: 3,
        after_harvest: 1,
        sprite: &[47, 48, 49, 50],
        gain: Some(("minecraft:carrot", 1)),
        ..DEFAULT
    },
    Card {
        id: 21,
        name: "potato",
        title: "Potato",
        tier: 2,
        stats: [0, 4, 0, 0, 2],
        attributes: &["Yellow", "Food", "Potato"],
        grow: Grow {
            below: 3,
            light_min: 9,
            ..GROW
        },
        harvest_min: 3,
        after_harvest: 1,
        sprite: &[47, 48, 49, 51],
        rule: Rule::Potato,
        ..DEFAULT
    },
];

/// The card with this name.
pub fn card(name: &str) -> Option<&'static Card> {
    CARDS.iter().find(|c| c.name == name)
}

/// `calculateRatioFor(a, b)`: how well card `a` crosses with a parent of card `b`.
pub fn cross_ratio(a: &Card, b: &Card) -> i32 {
    if a.id == b.id {
        return 500;
    }
    let mut ratio = 0;
    for (x, y) in a.stats.iter().zip(b.stats.iter()) {
        // Java falls through the switch: 0 gives +3, 1 gives +1, 2 gives 0, 3 and up give +2.
        ratio += match (x - y).abs() {
            0 => 3,
            1 => 1,
            2 => 0,
            _ => 2,
        };
    }
    for x in a.attributes {
        for y in b.attributes {
            if x.eq_ignore_ascii_case(y) {
                ratio += 5;
            }
        }
    }
    // UNCLEAR in the decompile: the penalty is read as 2 per tier b is below a.
    if b.tier < a.tier - 1 {
        ratio -= 2 * (a.tier - b.tier);
    }
    if b.tier - 3 > a.tier {
        ratio -= b.tier - a.tier;
    }
    ratio.max(0)
}

/// A per-size table; the last entry repeats past its end.
fn at(table: &[i32], size: i32) -> i32 {
    table[size.clamp(0, table.len() as i32 - 1) as usize]
}

impl Card {
    /// `desc`: the attributes on two lines, of two each.
    pub fn described(&self) -> [String; 2] {
        let line = |from: usize| {
            let rest = self.attributes.iter().skip(from).take(2).copied();
            rest.collect::<Vec<_>>().join(", ")
        };
        let more = if self.attributes.len() > 2 { "," } else { "" };
        [line(0) + more, line(2)]
    }

    /// `growthDuration(crop)`: the table, else `tier * 200`.
    pub fn growth_duration(&self, size: i32) -> i32 {
        if self.duration.is_empty() {
            self.tier * 200
        } else {
            at(self.duration, size)
        }
    }

    /// `getSpriteIndex(crop)`.
    pub fn sprite_index(&self, size: i32) -> i32 {
        at(self.sprite, size)
    }

    /// `canGrow(crop)`: the size rule, the light range, the nutrients and the block below.
    pub fn can_grow(&self, size: i32, light: i32, nutrients: i32, below: &str) -> bool {
        let g = self.grow;
        if size == g.always_at {
            return true;
        }
        let by_size = size < g.below || (size == g.below && g.floor == Some(below));
        by_size && (g.light_min..=g.light_max).contains(&light) && nutrients >= g.nutrients
    }

    /// `canBeHarvested(crop)`.
    pub fn can_harvest(&self, size: i32) -> bool {
        size >= self.harvest_min
    }

    /// `weightInfluences(crop, h, n, air)`, with the card's multipliers.
    pub fn influence(&self, humidity: i32, nutrients: i32, air: i32) -> i32 {
        let [h, n, a] = self.weight;
        (humidity * h + nutrients * n + air * a) / 10
    }

    /// `dropGainChance()`.
    pub fn gain_chance(&self) -> f32 {
        if self.gain_fixed > 0.0 {
            self.gain_fixed
        } else {
            0.95f32.powi(self.tier) * self.gain_scale
        }
    }

    /// `dropSeedChance()`: none at size 1, 0.25 at size 2, 0.5 from size 3, times 0.8^tier.
    pub fn seed_chance(&self, size: i32) -> f32 {
        let base = match size {
            ..=1 => 0.0,
            2 => 0.25,
            _ => 0.5,
        };
        base * 0.8f32.powi(self.tier)
    }

    /// Whether the card's `onEntityCollision` returns true (the trample check runs).
    pub fn collides(&self) -> bool {
        !matches!(self.rule, Rule::Weed | Rule::Reed | Rule::Stickreed)
    }

    /// `getSizeAfterHarvest()`, with the stickreed rule (3 - random(3) at size 4).
    pub fn after_harvest_size(&self, size: i32, rng: Rng<'_>) -> i32 {
        if self.after_harvest >= 0 {
            self.after_harvest
        } else if size >= 4 {
            3 - roll(rng, 3)
        } else {
            1
        }
    }

    /// `getGain()` for one drop at `size`: the item and its count.
    pub fn gain_drop(&self, size: i32, rng: Rng<'_>) -> Option<(&'static str, i32)> {
        match self.rule {
            Rule::Melon => Some(if roll(rng, 3) == 0 {
                ("minecraft:melon", 1)
            } else {
                ("minecraft:melon_slice", 2 + roll(rng, 4))
            }),
            Rule::Reed => Some(("minecraft:sugar_cane", size - 1)),
            Rule::Stickreed => Some(if size <= 3 {
                ("minecraft:sugar_cane", size - 1)
            } else {
                ("inrustrialcraft_2:sticky_resin", 1)
            }),
            Rule::Coffee => {
                if size == 4 {
                    None
                } else {
                    Some(("inrustrialcraft_2:coffee_beans", 1))
                }
            }
            Rule::Venomilia => match size {
                5 => Some(("inrustrialcraft_2:grin_powder", 1)),
                4 => Some(("minecraft:purple_dye", 1)),
                _ => None,
            },
            Rule::Redwheat => Some(if roll(rng, 2) == 1 {
                ("minecraft:redstone", 1)
            } else {
                ("minecraft:wheat", 1)
            }),
            Rule::Potato => Some(if roll(rng, 50) == 0 {
                ("minecraft:poisonous_potato", 1)
            } else {
                ("minecraft:potato", 1)
            }),
            _ => self.gain,
        }
    }
}
