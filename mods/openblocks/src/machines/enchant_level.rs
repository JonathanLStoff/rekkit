//! What the auto enchanting table's levels cost and need (`EnchantmentUtils`, `LiquidXpUtils`),
//! and which places around it count for its power, as around the game's own table.

use crate::xp::liquid_xp::level_to_liquid;

pub const LEAST: i32 = 1;
pub const MOST: i32 = 30;
/// More power than this counts for nothing.
const MOST_POWER: i32 = 15;
/// An empty slot counts as an item this easy to enchant.
pub const EMPTY: i32 = 30;

/// The original's server takes any number from its screen.
pub fn clamp_target_level(level: i32) -> i32 {
    level.clamp(LEAST, MOST)
}

/// What enchanting at `level` drains, in mB.
pub fn xp_required(level: i32, ratio: i32) -> u32 {
    level_to_liquid(clamp_target_level(level).unsigned_abs(), ratio)
}

/// The greatest level something with this enchantability reaches (`calcEnchantability`).
pub fn max_level(enchantability: i32, power: i32) -> i32 {
    if enchantability <= 0 {
        return 0;
    }
    let power = power.clamp(0, MOST_POWER);
    (8 + power / 2 + power).max(power * 2)
}

/// A column of two places a shelf counts in, one of them above the other, and the column between
/// it and the table; both from the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    pub shelf: [i32; 2],
    pub between: [i32; 2],
}

/// The heights of a column's places.
pub const HEIGHTS: [i32; 2] = [0, 1];

/// The ring of columns two blocks away.
pub fn columns() -> impl Iterator<Item = Column> {
    let ring = (-2..=2).flat_map(|x: i32| (-2..=2).map(move |z: i32| [x, z]));
    ring.filter(|[x, z]| x.abs() == 2 || z.abs() == 2)
        .map(|shelf| Column {
            shelf,
            between: shelf.map(|v| v / 2),
        })
}

/// The power of all the shelves together, whole as the original takes it.
pub fn power(shelves: impl Iterator<Item = f32>) -> i32 {
    let sum: f32 = shelves.filter(|power| power.is_finite()).sum();
    (sum as i32).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_stays_on_the_slider() {
        let clamped = [i32::MIN, 0, 1, 30, 31, i32::MAX].map(clamp_target_level);
        assert_eq!(clamped, [1, 1, 1, 30, 30, 30]);
    }

    #[test]
    fn a_level_costs_all_its_points() {
        assert_eq!(xp_required(1, 20), 340);
        assert_eq!(xp_required(5, 20), 1_700);
        assert_eq!(xp_required(30, 20), 16_500);
        assert_eq!(xp_required(31, 20), 16_500);
    }

    #[test]
    fn shelves_raise_the_level_up_to_thirty() {
        let levels = [0, 1, 7, 14, 15, 16, 32].map(|power| max_level(14, power));
        assert_eq!(levels, [8, 9, 18, 29, 30, 30, 30]);
        assert_eq!(max_level(1, 15), 30);
        assert_eq!(max_level(EMPTY, 0), 8);
        assert_eq!(max_level(0, 15), 0);
        assert_eq!(max_level(-1, 15), 0);
    }

    #[test]
    fn thirty_two_shelves_fit_around_it() {
        let all: Vec<_> = columns().collect();
        assert_eq!(all.len() * HEIGHTS.len(), 32);
        for (shelf, between) in [([2, 1], [1, 0]), ([-2, -2], [-1, -1]), ([0, 2], [0, 1])] {
            assert!(all.contains(&Column { shelf, between }));
        }
        assert!(all.iter().all(|column| column.between != [0, 0]));
    }

    #[test]
    fn odd_powers_of_other_blocks_do_no_harm() {
        assert_eq!(power([1.0; 15].into_iter()), 15);
        assert_eq!(power([0.5, 0.4].into_iter()), 0);
        assert_eq!(power([f32::NAN, f32::INFINITY, 2.0].into_iter()), 2);
        assert_eq!(power([-4.0].into_iter()), 0);
    }
}
