//! The pranks with what a player carries (`InventoryShuffleFlimFlam`, `UselessToolFlimFlam`,
//! `ItemDropFlimFlam`, `BaneFlimFlam`).

/// The inventory without armour and off hand.
pub const MAIN: u32 = 36;
/// The armour, feet to head.
pub const ARMOUR: std::ops::Range<u32> = 36..40;

pub const BANE: &str = "minecraft:bane_of_arthropods";
pub const BANE_LEVEL: i32 = 5;

/// How strong the enchantments of a useless tool are, as in an enchanting table.
pub const POWER: i32 = 30;

pub const TOOLS: [&str; 36] = [
    "minecraft:diamond_pickaxe",
    "minecraft:golden_pickaxe",
    "minecraft:iron_pickaxe",
    "minecraft:stone_pickaxe",
    "minecraft:wooden_pickaxe",
    "minecraft:diamond_shovel",
    "minecraft:golden_shovel",
    "minecraft:iron_shovel",
    "minecraft:stone_shovel",
    "minecraft:wooden_shovel",
    "minecraft:diamond_axe",
    "minecraft:golden_axe",
    "minecraft:iron_axe",
    "minecraft:stone_axe",
    "minecraft:wooden_axe",
    "minecraft:shears",
    "minecraft:diamond_helmet",
    "minecraft:golden_helmet",
    "minecraft:iron_helmet",
    "minecraft:leather_helmet",
    "minecraft:chainmail_helmet",
    "minecraft:diamond_chestplate",
    "minecraft:golden_chestplate",
    "minecraft:iron_chestplate",
    "minecraft:leather_chestplate",
    "minecraft:chainmail_chestplate",
    "minecraft:diamond_leggings",
    "minecraft:golden_leggings",
    "minecraft:iron_leggings",
    "minecraft:leather_leggings",
    "minecraft:chainmail_leggings",
    "minecraft:diamond_boots",
    "minecraft:golden_boots",
    "minecraft:iron_boots",
    "minecraft:leather_boots",
    "minecraft:chainmail_boots",
];

/// Any order of them is as probable as another. `below` gives a number from 0 to under the one it
/// is asked for.
pub fn shuffle<T>(slots: &mut [T], mut below: impl FnMut(i32) -> i32) {
    for end in (1..slots.len()).rev() {
        slots.swap(end, below(end as i32 + 1) as usize);
    }
}

/// Whether a stack loses one of its items; `drawn` is 0 to below 1.
pub fn is_thrown(drawn: f32) -> bool {
    drawn <= 0.5
}

/// Whether a stack gets the bane: one that no enchanting table would take.
pub fn takes_bane(most_in_a_stack: i32, wears_out: bool, enchanted: bool) -> bool {
    most_in_a_stack == 1 && !wears_out && !enchanted
}

/// A power that grows with the level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Power {
    base: i64,
    per_level_above_first: i64,
}

impl Power {
    fn at(self, level: i64) -> i64 {
        let more = self.per_level_above_first.saturating_mul(level - 1);
        more.saturating_add(self.base)
    }
}

/// What an enchantment costs in an enchanting table, as its data file has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Costs {
    max_level: u8,
    min_cost: Power,
    max_cost: Power,
}

impl Costs {
    /// `number` gives the number at a path of the file.
    pub fn read(number: impl Fn(&str) -> Option<i64>) -> Option<Self> {
        let power = |name| {
            Some(Power {
                base: number(&format!("/{name}/base"))?,
                per_level_above_first: number(&format!("/{name}/per_level_above_first"))?,
            })
        };
        Some(Self {
            max_level: number("/max_level")?.try_into().ok()?,
            min_cost: power("min_cost")?,
            max_cost: power("max_cost")?,
        })
    }

    /// The highest level a table gives with that power.
    pub fn level_at(&self, power: i32) -> Option<i32> {
        let fits = |&level: &i64| {
            let powers = self.min_cost.at(level)..=self.max_cost.at(level);
            powers.contains(&i64::from(power))
        };
        let mut levels = (1..=i64::from(self.max_level)).rev();
        levels.find(fits).map(|level| level as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shuffle_loses_and_doubles_nothing() {
        let mut seed = 7_i32;
        for count in [0, 1, 2, 36] {
            let mut slots: Vec<i32> = (0..count).collect();
            shuffle(&mut slots, |bound| {
                seed = (seed * 75 + 74) % 65537;
                seed % bound
            });
            if count == 36 {
                assert!(!slots.is_sorted());
            }
            slots.sort_unstable();
            assert!(slots.iter().copied().eq(0..count));
        }
    }

    #[test]
    fn every_order_can_come() {
        let mut seen = std::collections::BTreeSet::new();
        for a in 0..3 {
            for b in 0..2 {
                let mut slots = [1, 2, 3];
                let mut drawn = [a, b].into_iter();
                shuffle(&mut slots, |_| drawn.next().unwrap());
                seen.insert(slots);
            }
        }
        assert_eq!(seen.len(), 6);
    }

    #[test]
    fn half_of_them_are_thrown() {
        assert!(is_thrown(0.0) && is_thrown(0.5));
        assert!(!is_thrown(0.500_001));
    }

    #[test]
    fn sixteen_tools_and_twenty_pieces_of_armour() {
        let mut names = TOOLS.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 36);
        let kinds = ["_pickaxe", "_shovel", "_axe", "shears"];
        let tools = TOOLS
            .iter()
            .filter(|name| kinds.iter().any(|kind| name.ends_with(kind)));
        assert_eq!(tools.count(), 16);
        for piece in ["_helmet", "_chestplate", "_leggings", "_boots"] {
            assert_eq!(TOOLS.iter().filter(|name| name.ends_with(piece)).count(), 5);
        }
    }

    #[test]
    fn the_bane_is_for_what_no_table_takes() {
        assert!(takes_bane(1, false, false));
        assert!(!takes_bane(16, false, false));
        assert!(!takes_bane(1, true, false));
        assert!(!takes_bane(1, false, true));
    }

    fn costs(max_level: u8, min: [i64; 2], max: [i64; 2]) -> Costs {
        let power = |[base, per_level_above_first]: [i64; 2]| Power {
            base,
            per_level_above_first,
        };
        Costs {
            max_level,
            min_cost: power(min),
            max_cost: power(max),
        }
    }

    #[test]
    fn the_levels_of_a_table_at_power_thirty() {
        // Protection, unbreaking, silk touch and feather falling of the game.
        assert_eq!(costs(4, [1, 11], [12, 11]).level_at(30), Some(3));
        assert_eq!(costs(3, [5, 8], [55, 8]).level_at(30), Some(3));
        assert_eq!(costs(1, [15, 0], [65, 0]).level_at(30), Some(1));
        assert_eq!(costs(4, [5, 6], [11, 6]).level_at(30), None);
        assert_eq!(costs(255, [i64::MAX; 2], [i64::MAX; 2]).level_at(30), None);
    }
}
