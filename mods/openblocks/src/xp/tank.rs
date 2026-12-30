//! What a click on a tank does (`TileEntityTank.onBlockActivated`).

use crate::xp::liquid_xp::{liquid_to_xp, xp_to_liquid};

/// How much XP juice an empty hand takes from a tank with `held` mB, and the points it is: no more
/// than lifts the player to the next level, no less than one point.
pub fn drink(held: u32, wanted: u32, ratio: i32) -> Option<(u32, u32)> {
    let points = liquid_to_xp(held.min(xp_to_liquid(wanted, ratio)), ratio);
    (points > 0).then(|| (points, xp_to_liquid(points, ratio)))
}

/// The points a player has in their level of `size` points, `progress` (0 to 1) into it.
pub fn points_in_level(progress: f32, size: u32) -> u32 {
    (progress.clamp(0.0, 1.0) * size as f32).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drinks_up_to_the_next_level() {
        assert_eq!(drink(16_000, 7, 20), Some((7, 140)));
        assert_eq!(drink(99, 7, 20), Some((4, 80)));
        assert_eq!(drink(19, 7, 20), None);
        assert_eq!(drink(16_000, 0, 20), None);
        assert_eq!(drink(16_000, 7, 0), Some((7, 7)));
    }

    #[test]
    fn reads_the_bar_to_the_point() {
        for size in [7, 15, 112, 2000] {
            for points in 0..size {
                let progress = points as f32 / size as f32;
                assert_eq!(points_in_level(progress, size), points);
            }
        }
        assert_eq!(points_in_level(f32::NAN, 7), 0);
    }
}
