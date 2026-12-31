//! The mod's things in the game's chests (`Config#register`, which adds them to Forge's
//! `ChestGenHooks`). Today's tables are drawn from less often and weigh otherwise, so each thing
//! gets a pool of its own, drawn from once, with the chance that the original's chest has one.
//!
//! The reckoning, with 1.7.10's numbers from memory (the game's code is not in this repository): a
//! chest of a kind is filled with so many draws from a list of so much weight altogether. The mod's
//! own entries join that list, so a thing of weight `w` is missed by one draw with
//! `1 - w / (list + ours)`, and by all of them with that to the power of the draws; where their
//! number is drawn too, the chance is the mean over it.
//!
//! | chest | draws | weight |
//! |---|---|---|
//! | `dungeonChest` | 8 | 11 of 10, horse armours 5, 2 and 1, golden apple 1, book 1: 120 |
//! | `mineshaftCorridor` | 8 to 11 | iron, coal, two seeds 10, bread 15, gold, redstone, lapis 5, diamond, saddle 3, pickaxe, rail, armour, book 1: 80 |
//! | `villageBlacksmith` | 3 to 8 | iron 10, bread, apple 15, gold, six of iron, obsidian, sapling 5, diamond, saddle 3, three armours 1: 94 |
//! | `bonusChest` | 10 | sticks, planks, two logs 10, six tools and foods 24: 64 |

use std::ops::RangeInclusive;

/// A kind of chest that has some of the mod's things in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chest {
    Dungeon,
    Mineshaft,
    Blacksmith,
    Bonus,
}

impl Chest {
    /// The chest which is filled from the loot table `table` today.
    pub fn of(table: &str) -> Option<Self> {
        Some(match table {
            "minecraft:chests/simple_dungeon" => Self::Dungeon,
            "minecraft:chests/abandoned_mineshaft" => Self::Mineshaft,
            "minecraft:chests/village/village_weaponsmith" => Self::Blacksmith,
            "minecraft:chests/spawn_bonus_chest" => Self::Bonus,
            _ => return None,
        })
    }

    /// How often the original's chest is drawn for, and what its own list weighs.
    const fn draws(self) -> (RangeInclusive<i32>, u32) {
        match self {
            Self::Dungeon => (8..=8, 120),
            Self::Mineshaft => (8..=11, 80),
            Self::Blacksmith => (3..=8, 94),
            Self::Bonus => (10..=10, 64),
        }
    }

    /// The chance that a chest has a thing of this weight, where all the mod's things that are
    /// switched on weigh `ours`.
    pub fn chance(self, weight: u32, ours: u32) -> f64 {
        let (draws, list) = self.draws();
        let missed = 1.0 - f64::from(weight) / f64::from(list + ours);
        let counts = f64::from(draws.end() - draws.start() + 1);
        1.0 - draws.map(|n| missed.powi(n)).sum::<f64>() / counts
    }
}

/// What the mod puts into chests, each with a setting of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    DonationStation,
    SonicGlasses,
    TechnicolorGlasses,
    /// A red, a green and a blue one.
    PaintBrush,
    /// One of each pattern.
    Stencil,
}

impl Thing {
    pub const ALL: [Self; 5] = [
        Self::DonationStation,
        Self::SonicGlasses,
        Self::TechnicolorGlasses,
        Self::PaintBrush,
        Self::Stencil,
    ];

    pub fn is_in(self, chest: Chest) -> bool {
        match self {
            Self::SonicGlasses => chest == Chest::Dungeon,
            Self::PaintBrush => true,
            _ => matches!(chest, Chest::Dungeon | Chest::Mineshaft),
        }
    }
}

/// The weight of every entry of the mod: always one thing.
pub const WEIGHT: u32 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thing_is_in_the_chests_of_the_original() {
        let things = |table: &str| {
            let chest = Chest::of(table).unwrap();
            Thing::ALL.map(|thing| thing.is_in(chest))
        };
        assert_eq!(things("minecraft:chests/simple_dungeon"), [true; 5]);
        assert_eq!(
            things("minecraft:chests/abandoned_mineshaft"),
            [true, false, true, true, true]
        );
        let brushes = [false, false, false, true, false];
        assert_eq!(
            things("minecraft:chests/village/village_weaponsmith"),
            brushes
        );
        assert_eq!(things("minecraft:chests/spawn_bonus_chest"), brushes);
        assert_eq!(Chest::of("minecraft:chests/desert_pyramid"), None);
    }

    #[test]
    fn a_chest_has_a_thing_as_often_as_the_original_s() {
        let percent = |chest: Chest, weight, ours| (chest.chance(weight, ours) * 100.0).round();
        // The technicolor glasses alone, as the settings are by default.
        assert_eq!(percent(Chest::Dungeon, 2, 2), 12.0);
        assert_eq!(percent(Chest::Mineshaft, 2, 2), 21.0);
        // The three brushes alone.
        assert_eq!(percent(Chest::Blacksmith, 6, 6), 28.0);
        assert_eq!(percent(Chest::Bonus, 6, 6), 59.0);
        // Everything that can be switched on makes each thing rarer.
        assert_eq!(percent(Chest::Dungeon, 2, 42), 9.0);
    }
}
