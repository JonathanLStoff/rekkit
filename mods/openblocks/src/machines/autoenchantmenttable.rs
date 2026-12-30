//! The auto enchanting table's rules (`TileEntityAutoEnchantmentTable`, `BlockAutoEnchantmentTable`);
//! its levels are in `enchant_level`.

use std::collections::HashMap;
use std::hash::Hash;

use super::enchant_level::{clamp_target_level, MOST};
use super::tabs::OWN_BUTTONS;
use crate::xp::liquid_xp::level_to_liquid;

pub const INPUT: usize = 0;
pub const OUTPUT: usize = 1;
pub const SLOTS: usize = 2;
/// What its tank takes from its neighbours in a tick, in mB.
pub const DRINKS: u32 = 80;
/// How near a player opens the book, from the block's middle.
pub const REACH: f64 = 3.0;

/// The numbers of its automatic flags (`AutoSlots`).
pub const AUTO_INPUT: usize = 0;
pub const AUTO_OUTPUT: usize = 1;
pub const AUTO_XP: usize = 2;

/// The tank holds what the greatest level takes, in mB.
pub fn capacity(ratio: i32) -> u32 {
    level_to_liquid(MOST.unsigned_abs(), ratio)
}

/// The menu button that asks for a level.
pub fn button(level: i32) -> i32 {
    OWN_BUTTONS + level
}

/// The level a menu button asks for; None for one of the tabs'.
pub fn level_of(button: i32) -> Option<i32> {
    (button >= OWN_BUTTONS).then(|| clamp_target_level(button - OWN_BUTTONS))
}

/// How a letter flies from the shelf that far from the table; each roll is 0 to 1.
pub fn flight([x, y, z]: [i32; 3], rolls: [f32; 3]) -> [f64; 3] {
    let [a, b, c] = rolls.map(f64::from);
    [
        f64::from(x) + a - 0.5,
        f64::from(y) - b - 1.0,
        f64::from(z) + c - 0.5,
    ]
}

/// What is known of the tables that tick, and nothing of those that are gone.
#[derive(Debug)]
pub struct Known<K, T>(HashMap<K, (T, i64)>);

/// One that did not tick for so long is gone.
const FORGOTTEN: u64 = 200;

impl<K, T> Default for Known<K, T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<K: Eq + Hash, T: Default> Known<K, T> {
    /// The one at `key`, which ticks at the time `now`.
    pub fn ticking(&mut self, key: K, now: i64) -> &mut T {
        if !self.0.contains_key(&key) {
            // The time can also go back, in another world.
            self.0
                .retain(|_, (_, ticked)| now.abs_diff(*ticked) < FORGOTTEN);
        }
        let (known, ticked) = self.0.entry(key).or_default();
        *ticked = now;
        known
    }

    pub fn get(&self, key: &K) -> Option<&T> {
        self.0.get(key).map(|(known, _)| known)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machines::tabs::Change;

    #[test]
    fn the_tank_holds_level_thirty() {
        assert_eq!(capacity(20), 16_500);
    }

    #[test]
    fn a_button_is_a_level_or_a_tabs() {
        for level in 1..=30 {
            assert_eq!(level_of(button(level)), Some(level));
            assert_eq!(Change::of_button(button(level)), None);
        }
        assert_eq!(level_of(OWN_BUTTONS), Some(1));
        assert_eq!(level_of(i32::MAX), Some(30));
        for none in [0, -1, i32::MIN, 1, OWN_BUTTONS - 1] {
            assert_eq!(level_of(none), None);
        }
    }

    #[test]
    fn letters_come_from_the_shelf() {
        assert_eq!(flight([2, 1, -1], [0.5; 3]), [2.0, -0.5, -1.0]);
        assert_eq!(flight([0, 0, 2], [0.0, 1.0, 0.0]), [-0.5, -2.0, 1.5]);
    }

    #[test]
    fn those_that_are_gone_are_forgotten() {
        let mut known = Known::<u8, i32>::default();
        *known.ticking(0, 100) = 7;
        *known.ticking(1, 250) = 8;
        assert_eq!(*known.ticking(0, 260), 7);
        known.ticking(2, 455);
        assert_eq!((known.get(&0), known.get(&1)), (Some(&7), None));
        known.ticking(3, 5);
        assert_eq!(known.0.len(), 1);
    }
}
