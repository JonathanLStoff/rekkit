//! The XP bottler's screen (`GuiXPBottler`, `ContainerXPBottler`).

use super::tabs::{Tab, BLUE, GREEN, LIGHT_BLUE};
use super::xpbottler::{AUTO_INPUT, AUTO_OUTPUT, AUTO_XP};

pub const SIZE: [f32; 2] = [176.0, 151.0];
pub const SLOTS: [[f32; 2]; 2] = [[48.0, 30.0], [110.0, 30.0]];
pub const INVENTORY: [f32; 2] = [8.0, 69.0];
pub const GAUGE: [f32; 2] = [140.0, 18.0];
pub const PROGRESS: [f32; 2] = [72.0, 33.0];

/// In the order they stand.
pub const TABS: [Tab; 3] = [
    Tab::new(BLUE, "minecraft:glass_bottle", "openblocks.gui.autoextract").with_flag(AUTO_INPUT),
    Tab::new(GREEN, "minecraft:bucket", "openblocks.gui.autodrink").with_flag(AUTO_XP),
    Tab::new(
        LIGHT_BLUE,
        "minecraft:experience_bottle",
        "openblocks.gui.autoeject",
    )
    .with_flag(AUTO_OUTPUT)
    .shining(),
];
/// The name each tab's sides are saved under.
pub const SETS: [&str; 3] = ["glassSides", "xpSides", "xpBottleSides"];
