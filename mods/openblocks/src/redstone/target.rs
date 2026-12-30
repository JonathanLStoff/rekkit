//! The target's rules: which touch of an arrow scores, what a hit is worth and how long it holds.

/// Ticks a hit's strength holds, the tick of the hit among them.
pub const HELD: i32 = 10;

/// Half the width and the height of an arrow.
const ARROW: [f64; 2] = [0.25, 0.5];
/// A box touches a cell only when it reaches this far into it.
const SKIN: f64 = 0.001;
/// The bullseye's height in the block.
const BULLSEYE: f64 = 0.55;
/// How far a stuck arrow stands back from the point it hit.
const BACK: f64 = 0.05;

/// Whether an arrow at `at` (the middle of its underside) is in the cell `pos`.
pub fn in_cell(at: [f64; 3], pos: [i32; 3]) -> bool {
    let [side, height] = ARROW;
    let low = [at[0] - side, at[1], at[2] - side];
    let high = [at[0] + side, at[1] + height, at[2] + side];
    (0..3).all(|i| {
        let cell = f64::from(pos[i]);
        low[i] + SKIN < cell + 1.0 && high[i] - SKIN > cell
    })
}

/// Whether the touch of `arrow` scores: the second in a row by the same arrow does. All targets
/// share `last`, the arrow that touched one last.
pub fn touches_again(last: &mut Option<u32>, arrow: u32) -> bool {
    last.replace(arrow) == Some(arrow)
}

/// Where an arrow that flew with `velocity` comes to rest after it hit `at`.
pub fn rests_at(at: [f64; 3], velocity: [f64; 3]) -> [f64; 3] {
    let speed = velocity.iter().map(|v| v * v).sum::<f64>().sqrt();
    if speed == 0.0 {
        return at;
    }
    std::array::from_fn(|i| at[i] - velocity[i] / speed * BACK)
}

/// The strength of a hit by an arrow at `at` on the target at `pos`. `along_x` for a board that
/// looks east or west: the distance counts on the board's face only.
pub fn strength(at: [f64; 3], pos: [i32; 3], along_x: bool) -> u8 {
    let across = if along_x { 2 } else { 0 };
    let side = at[across] - (f64::from(pos[across]) + 0.5);
    let up = at[1] - (f64::from(pos[1]) + BULLSEYE);
    let steps = (side.hypot(up) * 32.0) as u8;
    15 - steps.min(15)
}

/// Whether an arrow is one that a player who walks into it picks up (`EntityArrow.onCollide`).
pub fn can_be_taken(stuck: bool, pickup: i8, shake: i8) -> bool {
    stuck && pickup == 1 && shake <= 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [i32; 3] = [10, 64, -3];

    fn off(side: f64) -> [f64; 3] {
        [10.5 + side, 64.55, -2.9]
    }

    #[test]
    fn strength_falls_by_one_each_thirty_second() {
        assert_eq!(strength(off(0.0), POS, false), 15);
        assert_eq!(strength(off(0.03), POS, false), 15);
        assert_eq!(strength(off(0.04), POS, false), 14);
        assert_eq!(strength(off(0.30), POS, false), 6);
        assert_eq!(strength(off(-0.46), POS, false), 1);
        assert_eq!(strength(off(0.47), POS, false), 0);
        assert_eq!(strength(off(40.0), POS, false), 0);
    }

    #[test]
    fn depth_does_not_count() {
        assert_eq!(strength([10.5, 64.55, 5.0], POS, false), 15);
        assert_eq!(strength([90.0, 64.55, -2.5], POS, true), 15);
        assert_eq!(strength([90.0, 64.55, -2.2], POS, true), 6);
    }

    #[test]
    fn the_second_touch_in_a_row_scores() {
        let mut last = None;
        assert!(!touches_again(&mut last, 7));
        assert!(touches_again(&mut last, 7));
        assert!(!touches_again(&mut last, 8));
        assert!(!touches_again(&mut last, 7));
    }

    #[test]
    fn an_arrow_is_in_the_cells_its_box_reaches() {
        assert!(in_cell([10.5, 64.5, -2.5], POS));
        assert!(in_cell([9.8, 64.5, -2.5], POS));
        assert!(!in_cell([9.7, 64.5, -2.5], POS));
        assert!(in_cell([10.5, 63.6, -2.5], POS));
        assert!(!in_cell([10.5, 65.0, -2.5], POS));
    }

    #[test]
    fn a_stuck_arrow_stands_back() {
        assert_eq!(rests_at([1.0, 2.0, 3.0], [0.0, 0.0, 2.0]), [1.0, 2.0, 2.95]);
        assert_eq!(rests_at([1.0, 2.0, 3.0], [0.0; 3]), [1.0, 2.0, 3.0]);
    }

    #[test]
    fn only_stuck_arrows_of_players_are_taken() {
        assert!(can_be_taken(true, 1, 0));
        assert!(!can_be_taken(false, 1, 0));
        assert!(!can_be_taken(true, 0, 0));
        assert!(!can_be_taken(true, 2, 0));
        assert!(!can_be_taken(true, 1, 5));
    }
}
