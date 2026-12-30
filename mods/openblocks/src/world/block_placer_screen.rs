//! The block placer's screen (`GuiBlockPlacer`, `ContainerBlockPlacer`); the item dropper's is
//! the same.

pub const SIZE: [f32; 2] = [176.0, 167.0];
/// The player's first row; the hotbar is 58 below it.
pub const INVENTORY: [f32; 2] = [8.0, 85.0];

/// `addInventoryGrid(62, 18, 3)`.
pub fn slots() -> [[f32; 2]; 9] {
    std::array::from_fn(|i| [62.0 + (i % 3) as f32 * 18.0, 18.0 + (i / 3) as f32 * 18.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_rows_of_three() {
        let slots = slots();
        assert_eq!(slots[0], [62.0, 18.0]);
        assert_eq!(slots[2], [98.0, 18.0]);
        assert_eq!(slots[3], [62.0, 36.0]);
        assert_eq!(slots[8], [98.0, 54.0]);
    }
}
