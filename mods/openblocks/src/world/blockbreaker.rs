//! The block breaker (`TileEntityBlockBreaker`): what it breaks, and how long it shows that it
//! was told to.

/// `redstoneAnimTimer` after each signal.
pub const LIT: i32 = 5;

/// What is left of the glow after one more tick; None when it goes out. It takes the tick after
/// the last one, as in the original.
pub fn count_down(left: i32) -> Option<i32> {
    (left > 0).then(|| left.min(LIT) - 1)
}

/// `canBreakBlock`. The original asks for the hardness in another cell (its z for its x).
pub fn can_break(block: &str, hardness: Option<f32>) -> bool {
    let air = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"].contains(&block);
    !air && block != "minecraft:bedrock" && hardness.is_some_and(|hardness| hardness > -1.0)
}

/// The piston's pitch for a random number from 0 to 1.
pub fn pitch(random: f32) -> f32 {
    random * 0.15 + 0.6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_out_in_the_sixth_tick() {
        let mut left = LIT;
        let mut ticks = 0;
        while let Some(next) = count_down(left) {
            left = next;
            ticks += 1;
        }
        assert_eq!(ticks, 5);
        assert_eq!(count_down(i32::MAX), Some(4));
        assert_eq!(count_down(i32::MIN), None);
    }

    #[test]
    fn leaves_what_no_player_breaks() {
        assert!(can_break("minecraft:stone", Some(1.5)));
        assert!(can_break("minecraft:short_grass", Some(0.0)));
        assert!(!can_break("minecraft:air", Some(0.0)));
        assert!(!can_break("minecraft:cave_air", Some(0.0)));
        assert!(!can_break("minecraft:bedrock", Some(3.0)));
        assert!(!can_break("minecraft:barrier", Some(-1.0)));
        assert!(!can_break("minecraft:stone", None));
    }

    #[test]
    fn a_little_lower_than_a_piston() {
        assert_eq!([pitch(0.0), pitch(1.0)], [0.6, 0.75]);
    }
}
