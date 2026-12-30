//! What the charged wands share: wear with Frugal, mending with Charging, and the count of a held pull
//! (`ItemWandBasic`, `EnchantmentFrugal`).

use crate::arcane_bore::{POTENCY, WAND_FORTUNE, level_of};
use crate::arcane_bore_dig::{CHARGING, FRUGAL, charge_period, wand_wears};
use std::collections::HashMap;

/// The longest pull of a stream, in ticks.
pub const PULL_TICKS: i32 = 50;
/// The vis that one mending costs.
pub const MEND_VIS: i32 = 1;

/// The charged wands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChargedWand {
    Fire,
    Lightning,
    Frost,
    Excavation,
    EqualTrade,
}

impl ChargedWand {
    pub const ALL: [Self; 5] = [
        Self::Fire,
        Self::Lightning,
        Self::Frost,
        Self::Excavation,
        Self::EqualTrade,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Fire => "thaumrust_3:wand_of_fire",
            Self::Lightning => "thaumrust_3:wand_of_lightning",
            Self::Frost => "thaumrust_3:wand_of_frost",
            Self::Excavation => "thaumrust_3:wand_of_excavation",
            Self::EqualTrade => "thaumrust_3:wand_of_equal_trade",
        }
    }

    /// How much wear breaks it.
    pub fn durability(self) -> u32 {
        match self {
            Self::EqualTrade => 1500,
            _ => 2000,
        }
    }

    /// The uses left on a wand with this damage.
    pub fn uses_left(self, damage: u32) -> i32 {
        self.durability().saturating_sub(damage).cast_signed()
    }

    /// The wear that one mending takes off.
    pub fn mends(self) -> u32 {
        match self {
            Self::EqualTrade => 4,
            _ => 5,
        }
    }

    /// The damage after a mending in this tick, if one is due; it still has to be paid with [`MEND_VIS`].
    /// `age` is the carrier's, in ticks.
    pub fn mended(self, enchants: Enchants, damage: u32, age: i32) -> Option<u32> {
        let period = charge_period(enchants.charging)?;
        let due = damage > 0 && i64::from(age) % period == 0;
        due.then(|| damage.saturating_sub(self.mends()))
    }

    /// Whether a pull of `count` (ticks, or blocks for Excavation) ends for want of uses.
    pub fn pull_ends(self, count: i32, damage: u32) -> bool {
        count > self.uses_left(damage)
    }

    /// The wear for a pull of `count`, before Frugal: never more than what breaks the wand.
    pub fn pull_wear(self, count: i32, damage: u32) -> i32 {
        count.clamp(0, self.uses_left(damage) + 1)
    }
}

/// The levels of a wand's enchantments that matter to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Enchants {
    pub potency: u32,
    pub frugal: u32,
    pub charging: u32,
    /// Wand Fortune (`getTreasure`).
    pub treasure: u32,
}

impl Enchants {
    pub fn of(enchantments: &[(String, u32)]) -> Self {
        Self {
            potency: level_of(enchantments, POTENCY),
            frugal: level_of(enchantments, FRUGAL),
            charging: level_of(enchantments, CHARGING),
            treasure: level_of(enchantments, WAND_FORTUNE),
        }
    }

    /// What Frugal leaves of `amount` wear: each unit has its own `roll`, in 0..1.
    pub fn wear(self, amount: i32, mut roll: impl FnMut() -> f32) -> i32 {
        let worn = (0..amount).filter(|_| wand_wears(self.frugal, roll()));
        worn.count() as i32
    }
}

/// The running pull of each player. The original kept one count for everyone.
#[derive(Debug, Default)]
pub struct Pulls(HashMap<u128, (ChargedWand, i32)>);

impl Pulls {
    /// Counts `amount` more for the player's pull and returns the total; another wand starts a new pull.
    pub fn add(&mut self, player: u128, wand: ChargedWand, amount: i32) -> i32 {
        let pull = self.0.entry(player).or_insert((wand, 0));
        if pull.0 != wand {
            *pull = (wand, 0);
        }
        pull.1 += amount;
        pull.1
    }

    /// Ends the player's pull and returns its count: 0 if there was none with this wand, or it was ended already.
    pub fn end(&mut self, player: u128, wand: ChargedWand) -> i32 {
        match self.0.remove(&player) {
            Some((pulled, count)) if pulled == wand => count,
            _ => 0,
        }
    }

    pub fn forget(&mut self, player: u128) {
        self.0.remove(&player);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHARGED: Enchants = Enchants {
        potency: 0,
        frugal: 0,
        charging: 1,
        treasure: 0,
    };

    /// The wear left of `amount` with evenly spread rolls.
    fn worn(frugal: u32, amount: i32) -> i32 {
        let enchants = Enchants {
            frugal,
            ..Enchants::default()
        };
        let mut at = 0;
        enchants.wear(amount, || {
            at += 1;
            ((at - 1) % 10) as f32 / 10.0 + 0.05
        })
    }

    #[test]
    fn frugal_spares_a_fifth_a_level() {
        assert_eq!(
            [0, 1, 2, 3].map(|level| worn(level, 100)),
            [100, 80, 60, 40]
        );
        assert_eq!(worn(5, 100), 0);
        assert_eq!(worn(0, 0), 0);
        assert_eq!(worn(0, -5), 0);
    }

    #[test]
    fn charging_mends_every_50_ticks() {
        let fire = ChargedWand::Fire;
        assert_eq!(fire.mended(CHARGED, 100, 150), Some(95));
        assert_eq!(fire.mended(CHARGED, 100, 151), None);
        assert_eq!(fire.mended(CHARGED, 3, 50), Some(0));
        assert_eq!(fire.mended(CHARGED, 0, 50), None);
        assert_eq!(fire.mended(Enchants::default(), 100, 50), None);
        assert_eq!(ChargedWand::EqualTrade.mended(CHARGED, 100, 50), Some(96));
    }

    #[test]
    fn a_pull_never_takes_more_than_breaks_the_wand() {
        let fire = ChargedWand::Fire;
        assert_eq!(fire.pull_wear(20, 0), 20);
        assert_eq!(fire.pull_wear(PULL_TICKS, 1990), 11);
        assert_eq!(fire.pull_wear(-1, 0), 0);
        assert!(!fire.pull_ends(10, 1990));
        assert!(fire.pull_ends(11, 1990));
        assert_eq!(ChargedWand::EqualTrade.uses_left(1499), 1);
    }

    #[test]
    fn levels_are_read_by_name() {
        let list = [("potency", 3), ("wandfortune", 2), ("frugal", 1)]
            .map(|(name, level)| (format!("thaumrust_3:{name}"), level));
        let read = Enchants::of(&list);
        assert_eq!((read.potency, read.treasure), (3, 2));
        assert_eq!((read.frugal, read.charging), (1, 0));
    }

    #[test]
    fn players_pull_apart() {
        let (fire, lightning) = (ChargedWand::Fire, ChargedWand::Lightning);
        let mut pulls = Pulls::default();
        pulls.add(1, fire, 1);
        assert_eq!(pulls.add(1, fire, 1), 2);
        assert_eq!(pulls.add(2, fire, 1), 1);
        assert_eq!(pulls.end(1, fire), 2);
        assert_eq!(pulls.end(1, fire), 0);
        assert_eq!(pulls.add(2, lightning, 1), 1);
        assert_eq!(pulls.end(2, fire), 0);
        pulls.add(3, fire, 7);
        pulls.forget(3);
        assert_eq!(pulls.end(3, fire), 0);
    }
}
