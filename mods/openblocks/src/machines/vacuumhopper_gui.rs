//! The vacuum hopper's screen (`GuiVacuumHopper`, `ContainerVacuumHopper`).

use super::tabs::{Tab, BLUE, LIGHT_BLUE};
use super::vacuumhopper::SLOTS;

pub const SIZE: [f32; 2] = [176.0, 151.0];
pub const INVENTORY: [f32; 2] = [8.0, 69.0];
pub const GAUGE: [f32; 2] = [140.0, 18.0];

/// Two rows of five.
pub fn slots() -> [[f32; 2]; SLOTS] {
    std::array::from_fn(|i| [44.0 + (i % 5) as f32 * 18.0, 20.0 + (i / 5) as f32 * 18.0])
}

pub const TABS: [Tab; 2] = [
    Tab::new(LIGHT_BLUE, "minecraft:chest", "openblocks.gui.item_outputs"),
    Tab::new(
        BLUE,
        "minecraft:experience_bottle",
        "openblocks.gui.xp_outputs",
    )
    .shining(),
];
/// The name each tab's sides are saved under.
pub const SETS: [&str; 2] = ["itemOutputs", "xpOutputs"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slots_stand_where_the_container_puts_them() {
        assert_eq!(slots()[0], [44.0, 20.0]);
        assert_eq!(slots()[4], [116.0, 20.0]);
        assert_eq!(slots()[9], [116.0, 38.0]);
    }
}
