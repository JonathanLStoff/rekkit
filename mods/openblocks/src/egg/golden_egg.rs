//! The golden egg as a block (`BlockGoldenEgg`): what it is called and what it saves.

pub const GOLDEN_EGG: &str = "openblocks:goldenegg";
/// The saved stage, by its number.
pub const STAGE: &str = "stage";
/// The power of the blast it hatches with.
pub const BLAST: f32 = 2.0;

/// The middle of its block: there it bursts, and there the mini me appears.
pub fn middle(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|c| f64::from(c) + 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_is_half_a_block_in() {
        assert_eq!(middle([1, -2, 0]), [1.5, -1.5, 0.5]);
    }
}
