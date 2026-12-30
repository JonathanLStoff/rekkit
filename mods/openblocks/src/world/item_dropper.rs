//! The item dropper (`TileEntityItemDropper`): where its item starts.

/// `EntityPlayer`'s own, for an item a player drops.
pub const PICKUP_DELAY: u32 = 40;

/// The item's place. The original's player hangs 1.5 under the block and drops it 0.3 under the
/// eyes (1.62); its item's place was the item's middle, 0.125 above today's.
pub fn drops_at([x, y, z]: [i32; 3]) -> [f64; 3] {
    let y = f64::from(y) - 1.5 + 1.62 - 0.3 - 0.125;
    [f64::from(x) + 0.5, y, f64::from(z) + 0.5]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_right_under_the_block() {
        let [x, y, z] = drops_at([3, 10, -2]);
        assert_eq!([x, z], [3.5, -1.5]);
        assert!((y - 9.695).abs() < 1e-9);
        // An item is 0.25 tall: it does not touch the dropper.
        assert!(y + 0.25 < 10.0);
    }
}
