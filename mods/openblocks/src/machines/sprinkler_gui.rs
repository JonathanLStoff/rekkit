//! The sprinkler's screen (`GuiSprinkler`, `ContainerSprinkler`): nine slots and nothing else.

use super::sprinkler::SLOTS;

pub const SIZE: [f32; 2] = [176.0, 167.0];
pub const INVENTORY: [f32; 2] = [8.0, 85.0];

/// Three rows of three.
pub fn slots() -> [[f32; 2]; SLOTS] {
    std::array::from_fn(|i| [62.0 + (i % 3) as f32 * 18.0, 18.0 + (i / 3) as f32 * 18.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slots_stand_where_the_container_puts_them() {
        assert_eq!(slots()[0], [62.0, 18.0]);
        assert_eq!(slots()[2], [98.0, 18.0]);
        assert_eq!(slots()[8], [98.0, 54.0]);
    }
}
