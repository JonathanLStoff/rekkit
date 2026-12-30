//! `ExplosiveEnchantmentsHandler`: armour that burns gunpowder. Boots turn a fall into a blast and
//! a high jump, the other pieces answer a hit with a blast.

pub const ID: &str = "openblocks:explosive";
pub const GUNPOWDER: &str = "minecraft:gunpowder";

/// What one level of the enchantment does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    jump_base: f64,
    height_cap: f64,
    pub jump_blast: f32,
    pub armour_blast: f32,
    /// May break blocks, if the settings let it.
    pub breaks_blocks: bool,
    pub gunpowder: u32,
}

const LEVELS: [Level; 3] = [
    Level {
        jump_base: 0.1,
        height_cap: 5.0,
        jump_blast: 5.0,
        armour_blast: 1.0,
        breaks_blocks: false,
        gunpowder: 1,
    },
    Level {
        jump_base: 0.75,
        height_cap: 7.5,
        jump_blast: 10.0,
        armour_blast: 2.0,
        breaks_blocks: false,
        gunpowder: 2,
    },
    Level {
        jump_base: 1.0,
        height_cap: 10.0,
        jump_blast: 5.0,
        armour_blast: 4.0,
        breaks_blocks: true,
        gunpowder: 4,
    },
];

/// A level from a command, above the highest, does nothing, as in the original.
pub fn level(of: u32) -> Option<&'static Level> {
    LEVELS.get(usize::try_from(of).ok()?.checked_sub(1)?)
}

impl Level {
    /// The first of `stacks` (a count each) that has enough: small ones are not put together.
    pub fn pays<S>(&self, stacks: impl IntoIterator<Item = (S, u32)>) -> Option<(S, u32)> {
        stacks
            .into_iter()
            .find(|&(_, count)| count >= self.gunpowder)
    }

    /// How much faster the jump after a fall of `height` blocks is.
    pub fn boost(&self, height: f64) -> Boost {
        Boost(self.jump_base + height.max(0.0).sqrt().min(self.height_cap))
    }
}

/// Whether a landing sets the boots off.
pub fn falls(distance: f64, sneaking: bool) -> bool {
    distance > 4.0 && !sneaking
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boost(f64);

/// Of the speed a jump starts with, what is left after its first tick, plus the way that tick
/// would have made: the game is given the sideways part a tick late, and the jump still ends where
/// the original's does. Ground of the usual slipperiness brakes to 0.546, air to 0.91.
const LATE: f64 = 0.546 + 0.09;

impl Boost {
    pub fn read(value: f64) -> Option<Self> {
        (value.is_finite() && value > 0.0).then_some(Self(value))
    }

    pub fn value(self) -> f64 {
        self.0
    }

    pub fn upwards(self) -> f64 {
        self.0
    }

    fn sideways(self) -> f64 {
        5.0 * self.0
    }

    /// What a tick later is added to the speed of a jump that began with `velocity`.
    pub fn push(self, [x, _, z]: [f64; 3]) -> [f64; 2] {
        [x, z].map(|v| v * (self.sideways() - 1.0) * LATE)
    }
}

/// A piece that answers hits. Boots do not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Helmet,
    Chestplate,
    Leggings,
}

/// The pieces in a random order; `below(n)` is a random number from 0 to n - 1.
pub fn order(mut below: impl FnMut(u32) -> u32) -> [Piece; 3] {
    let mut pieces = [Piece::Chestplate, Piece::Helmet, Piece::Leggings];
    for last in [2, 1] {
        let other = below(last as u32 + 1) as usize;
        pieces.swap(last, other.min(last));
    }
    pieces
}

/// Whether a hit is one of those the armour answers: an arrow or a blow, from somebody. Blasts are
/// not, so none sets off another.
pub fn answers(damage_type: &str, from_somebody: bool) -> bool {
    from_somebody
        && matches!(
            damage_type,
            "minecraft:arrow"
                | "minecraft:player_attack"
                | "minecraft:mob_attack"
                | "minecraft:mob_attack_no_aggro"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        let blasts = |of| level(of).map(|it| (it.jump_blast, it.armour_blast, it.gunpowder));
        assert_eq!(blasts(1), Some((5.0, 1.0, 1)));
        assert_eq!(blasts(2), Some((10.0, 2.0, 2)));
        assert_eq!(blasts(3), Some((5.0, 4.0, 4)));
        for none in [0, 4, 255] {
            assert_eq!(level(none), None);
        }
        let breaks: Vec<_> = LEVELS.iter().map(|it| it.breaks_blocks).collect();
        assert_eq!(breaks, [false, false, true]);
    }

    #[test]
    fn gunpowder_is_taken_from_one_stack() {
        let third = level(3).unwrap();
        assert_eq!(third.pays([(0, 3), (1, 2)]), None);
        assert_eq!(third.pays([(0, 3), (5, 4), (6, 64)]), Some((5, 4)));
    }

    #[test]
    fn a_landing_needs_more_than_four_blocks_and_no_sneaking() {
        assert!(!falls(4.0, false));
        assert!(falls(4.01, false));
        assert!(!falls(20.0, true));
    }

    #[test]
    fn boosts() {
        let up = |of, height| level(of).unwrap().boost(height).upwards();
        assert!((up(1, 7.0) - 2.7458).abs() < 1e-3);
        assert!((up(2, 7.0) - 3.3958).abs() < 1e-3);
        assert!((up(3, 7.0) - 3.6458).abs() < 1e-3);
        assert_eq!(up(1, 400.0), 5.1);
        assert_eq!(up(3, 400.0), 11.0);
    }

    #[test]
    fn a_late_push_ends_where_the_original_jump_does() {
        let boost = level(1).unwrap().boost(9.0);
        let start = 0.3;
        // What the ground leaves of a tick, then what the air leaves of each one after it.
        let way = |first: f64, after: f64| first + after / (1.0 - 0.91);
        let original = way(start * boost.sideways(), start * boost.sideways() * 0.546);
        let [push, _] = boost.push([start, 0.42, 0.0]);
        let ours = way(start, start * 0.546 + push);
        assert!((original - ours).abs() < 1e-9);
    }

    #[test]
    fn a_boost_is_read_back() {
        let boost = level(2).unwrap().boost(5.0);
        assert_eq!(Boost::read(boost.value()), Some(boost));
        assert_eq!(Boost::read(f64::NAN), None);
        assert_eq!(Boost::read(-1.0), None);
    }

    #[test]
    fn each_order_comes() {
        let mut seen = Vec::new();
        for a in 0..3 {
            for b in 0..2 {
                let mut draws = [a, b].into_iter();
                let order = order(|_| draws.next().unwrap());
                assert!(!seen.contains(&order));
                seen.push(order);
            }
        }
        assert_eq!(seen.len(), 6);
    }

    #[test]
    fn only_blows_and_arrows_are_answered() {
        for kind in ["arrow", "player_attack", "mob_attack"] {
            assert!(answers(&format!("minecraft:{kind}"), true));
            assert!(!answers(&format!("minecraft:{kind}"), false));
        }
        for kind in ["thorns", "magic", "player_explosion", "explosion", "fall"] {
            assert!(!answers(&format!("minecraft:{kind}"), true));
        }
    }
}
