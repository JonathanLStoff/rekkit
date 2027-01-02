pub const GOLDEN_EGG: &str = "openblocks:goldenegg";
pub const STAGE: &str = "stage";
pub const BLAST: f32 = 2.0;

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
