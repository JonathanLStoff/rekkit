//! The XP shower (`TileEntityXPShower`): how it turns the liquid of the tank behind it into orbs.

use crate::xp::liquid_xp::{liquid_to_xp, xp_to_liquid};

/// What its own tank holds, in mB. One pull fills it.
pub const SIZE: u32 = 1000;

const PERIOD: i64 = 3;

pub fn works_at(time: i64) -> bool {
    time.rem_euclid(PERIOD) == 0
}

/// What `mb` in its tank come out as: the whole points, and the mB that stay.
pub fn pour(mb: u32, ratio: i32) -> (u32, u32) {
    let points = liquid_to_xp(mb, ratio);
    (points, mb.saturating_sub(xp_to_liquid(points, ratio)))
}

/// The game's sizes of an orb (`EntityXPOrb.getXPSplit`).
const ORBS: [i16; 11] = [2477, 1237, 617, 307, 149, 73, 37, 17, 7, 3, 1];

/// The orbs `points` come out as, the largest first.
pub fn orbs(points: u32) -> Vec<i16> {
    let mut left = points;
    let mut out = Vec::new();
    for size in ORBS {
        let worth = u32::from(size.unsigned_abs());
        out.extend((0..left / worth).map(|_| size));
        left %= worth;
    }
    out
}

/// The step from a shower that faces `facing` to the block it hangs on.
pub fn behind(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "south" => Some([0, 0, -1]),
        "north" => Some([0, 0, 1]),
        "east" => Some([-1, 0, 0]),
        "west" => Some([1, 0, 0]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_in_every_third_tick() {
        assert_eq!((0..30).filter(|&t| works_at(t)).count(), 10);
    }

    #[test]
    fn whole_points_leave_and_the_rest_stays() {
        assert_eq!(pour(1000, 20), (50, 0));
        assert_eq!(pour(250, 20), (12, 10));
        assert_eq!(pour(19, 20), (0, 19));
        assert_eq!(pour(0, 20), (0, 0));
        for ratio in [0, 1, 3, 20, 5000] {
            for mb in 0..=SIZE {
                let (points, left) = pour(mb, ratio);
                assert_eq!(xp_to_liquid(points, ratio) + left, mb);
            }
        }
    }

    #[test]
    fn points_split_as_the_game_splits_them() {
        assert_eq!(orbs(12), [7, 3, 1, 1]);
        assert_eq!(orbs(50), [37, 7, 3, 3]);
        assert_eq!(orbs(25), [17, 7, 1]);
        assert_eq!(orbs(0), []);
        for points in 0..1200 {
            let sum: u32 = orbs(points).iter().map(|&o| o as u32).sum();
            assert_eq!(sum, points);
        }
    }

    #[test]
    fn hangs_on_the_block_opposite_its_face() {
        assert_eq!(behind("east"), Some([-1, 0, 0]));
        assert_eq!(behind("north"), Some([0, 0, 1]));
        assert_eq!(behind("up"), None);
    }
}
