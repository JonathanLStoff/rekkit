//! When a mob leaves its trophy (`TrophyHandler.onLivingDrops`).

use super::trophy_kinds::Trophy;
use crate::base::config::trophy_drop_result;

/// The ticks nobody can pick it up for.
pub const DELAY: u32 = 10;

/// The trophy a mob of the type `mob` leaves. `hit` is whether a player hurt it of late, `rolls`
/// are two random numbers from 0 to 1.
pub fn left(
    mob: &str,
    hit: bool,
    looting: i32,
    chance: f64,
    rolls: impl FnOnce() -> [f64; 2],
) -> Option<Trophy> {
    if !hit {
        return None;
    }
    let kind = Trophy::of_mob(mob)?;
    (trophy_drop_result(f64::from(looting), chance, rolls()) > 0.0).then_some(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How often one is left, with the bias in its middle: the chance is a line in both rolls.
    fn chance(looting: f64) -> f64 {
        trophy_drop_result(looting, 0.001, [0.5, 0.0])
    }

    #[test]
    fn the_chance_is_the_originals() {
        assert!((chance(0.0) - 0.000_125).abs() < 1e-12);
        assert!((chance(3.0) - 0.003_125).abs() < 1e-12);
        assert!((0..=3).all(|looting| chance(f64::from(looting)) < 1.0));
    }

    #[test]
    fn only_a_mob_with_a_trophy_that_a_player_hit_leaves_one() {
        let sure = || [0.5, 0.0];
        let cow = "minecraft:cow";
        assert_eq!(left(cow, true, 0, 1.0, sure), Some(Trophy::Cow));
        assert_eq!(left(cow, false, 0, 1.0, sure), None);
        assert_eq!(left("minecraft:horse", true, 0, 1.0, sure), None);
        assert_eq!(left(cow, true, 3, 0.001, || [0.0, 0.9]), None);
    }
}
