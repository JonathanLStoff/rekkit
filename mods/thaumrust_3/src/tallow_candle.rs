//! Tallow candles: one rule for all 16 colours. They stand only on a solid top, fall off as their own item when
//! it goes, and burn with smoke and a flame. Nothing is saved: the colour is the block itself.

use crate::{arcane_bore_base, infernal_furnace};

/// Every colour, in the order of the original's metadata (white first).
pub const BLOCKS: [&str; 16] = [
    "thaumrust_3:tallow_candle",
    "thaumrust_3:orange_tallow_candle",
    "thaumrust_3:magenta_tallow_candle",
    "thaumrust_3:light_blue_tallow_candle",
    "thaumrust_3:yellow_tallow_candle",
    "thaumrust_3:lime_tallow_candle",
    "thaumrust_3:pink_tallow_candle",
    "thaumrust_3:gray_tallow_candle",
    "thaumrust_3:light_gray_tallow_candle",
    "thaumrust_3:cyan_tallow_candle",
    "thaumrust_3:purple_tallow_candle",
    "thaumrust_3:blue_tallow_candle",
    "thaumrust_3:brown_tallow_candle",
    "thaumrust_3:green_tallow_candle",
    "thaumrust_3:red_tallow_candle",
    "thaumrust_3:black_tallow_candle",
];

/// Where the flame is in the candle's block.
const FLAME: [f64; 3] = [0.5, 0.7, 0.5];

/// The block a candle at `pos` stands on.
pub fn support(pos: [i32; 3]) -> [i32; 3] {
    [pos[0], pos[1] - 1, pos[2]]
}

/// Whether a block calls its own top solid, whatever its shape: the arcane bore's base
/// (`BlockWoodenDevice#isBlockSolidOnSide`) and all of the infernal furnace but its heart
/// (`BlockArcaneFurnace#isBlockSolidOnSide`). `part` is the furnace's state property.
pub fn calls_itself_solid(block: &str, part: Option<&str>) -> bool {
    match block {
        arcane_bore_base::BLOCK => true,
        infernal_furnace::BLOCK => part.is_some_and(|part| part != infernal_furnace::HEART),
        _ => false,
    }
}

/// Whether a candle falls off, by whether its support has a solid top (`None`: not loaded, so it stays).
pub fn falls(solid_top: Option<bool>) -> bool {
    solid_top == Some(false)
}

/// Where the smoke and the flame of a candle at `pos` appear; neither moves by itself.
pub fn flame(pos: [i32; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| f64::from(pos[axis]) + FLAME[axis])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixteen_different_colours() {
        let mut blocks = BLOCKS.to_vec();
        blocks.sort_unstable();
        blocks.dedup();
        assert_eq!(blocks.len(), 16);
    }

    #[test]
    fn stands_on_the_block_below_while_its_top_is_solid() {
        assert_eq!(support([3, 64, -5]), [3, 63, -5]);
        assert!(!falls(Some(true)));
        assert!(falls(Some(false)));
        assert!(!falls(None));
    }

    #[test]
    fn stands_on_the_bore_base_and_the_furnace_but_not_its_heart() {
        assert!(calls_itself_solid("thaumrust_3:arcane_bore_base", None));
        for part in 1..=10 {
            let part = part.to_string();
            assert!(calls_itself_solid(infernal_furnace::BLOCK, Some(&part)));
        }
        assert!(!calls_itself_solid(infernal_furnace::BLOCK, Some("0")));
        assert!(!calls_itself_solid("thaumrust_3:arcane_bore", None));
        assert!(!calls_itself_solid("minecraft:glass", None));
    }

    #[test]
    fn burns_in_the_middle_at_seven_tenths() {
        assert_eq!(flame([0, 0, 0]), [0.5, 0.7, 0.5]);
        assert_eq!(flame([-2, 64, 7]), [-1.5, 64.7, 7.5]);
    }
}
