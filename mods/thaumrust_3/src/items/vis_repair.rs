//! Repair by vis: gear with the Repair enchantment mends by itself in a player's hotbar or worn as armour
//! (`EventHandler#livingTick`, `#doRepair`).

use crate::arcane_bore::level_of;
use crate::arcane_bore_dig::{MEND, REPAIR, mend_period};

/// The tag of all that mends: thaumium and elemental gear, robes, goggles and Traveller boots.
pub const REPAIRABLE: &str = "thaumrust_3:enchantable/vis_repairable";
/// The vis that one mending costs.
pub const MEND_VIS: i32 = 1;

/// Whether gear mends in that slot of a player, by the game's own numbers: the hotbar is 0 to 8, the armour 100 to
/// 103. The rest of the pack does not, nor the off hand, which the original did not have.
pub fn mends_in(slot: i32) -> bool {
    matches!(slot, 0..=8 | 100..=103)
}

/// The damage after a mending in this tick, if one is due; it still has to be paid with [`MEND_VIS`].
/// `age` is the carrier's, in ticks, so all pieces of one level mend in the same tick.
pub fn mended(enchantments: &[(String, u32)], damage: u32, age: i32) -> Option<u32> {
    if damage == 0 {
        return None;
    }
    let period = mend_period(level_of(enchantments, REPAIR))?;
    (i64::from(age) % period == 0).then(|| damage.saturating_sub(MEND))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repair(level: u32) -> Vec<(String, u32)> {
        vec![("minecraft:unbreaking".into(), 3), (REPAIR.into(), level)]
    }

    /// The mendings in 400 ticks.
    fn mendings(enchantments: &[(String, u32)]) -> usize {
        let due = |age: &i32| mended(enchantments, 100, *age).is_some();
        (1..=400).filter(due).count()
    }

    #[test]
    fn level_one_mends_every_40_ticks_and_two_every_20() {
        assert_eq!(mendings(&repair(1)), 10);
        assert_eq!(mendings(&repair(2)), 20);
        assert_eq!(mended(&repair(1), 100, 20), None);
        assert_eq!(mended(&repair(1), 100, 40), Some(99));
        assert_eq!(mended(&repair(2), 100, 20), Some(99));
    }

    #[test]
    fn only_the_hotbar_and_the_armour_mend() {
        let slots: Vec<i32> = (-200..200).filter(|slot| mends_in(*slot)).collect();
        assert_eq!(slots, [0, 1, 2, 3, 4, 5, 6, 7, 8, 100, 101, 102, 103]);
    }

    #[test]
    fn higher_levels_are_faster_but_never_under_5_ticks() {
        assert_eq!(mendings(&repair(7)), 40);
        assert_eq!(mendings(&repair(10)), 80);
        assert_eq!(mendings(&repair(255)), 80);
    }

    #[test]
    fn whole_gear_and_gear_without_repair_do_not_mend() {
        assert_eq!(mended(&repair(2), 0, 40), None);
        assert_eq!(mended(&repair(2), 1, 40), Some(0));
        assert_eq!(mendings(&repair(0)), 0);
        assert_eq!(mendings(&[("minecraft:mending".into(), 1)]), 0);
        assert_eq!(mendings(&[]), 0);
    }
}
