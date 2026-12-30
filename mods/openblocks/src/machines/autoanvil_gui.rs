//! The auto anvil's screen (`GuiAutoAnvil`, `ContainerAutoAnvil`).

use super::autoanvil::{AUTO_MODIFIER, AUTO_OUTPUT, AUTO_TOOL, AUTO_XP};
use super::tabs::{Tab, BLUE, GREEN, LIGHT_BLUE, YELLOW};
use crate::redstone::bigbutton_screen::Piece;

pub const SIZE: [f32; 2] = [176.0, 175.0];
/// Tool, modifier, output.
pub const SLOTS: [[f32; 2]; 3] = [[14.0, 40.0], [56.0, 40.0], [110.0, 40.0]];
pub const INVENTORY: [f32; 2] = [8.0, 93.0];
pub const GAUGE: [f32; 2] = [140.0, 30.0];

/// The hammer and the plus (`Sprites`).
pub const MARKS: [Piece; 2] = [
    Piece {
        from: [0.0, 233.0, 23.0, 23.0],
        to: [80.0, 34.0, 23.0, 23.0],
    },
    Piece {
        from: [23.0, 242.0, 13.0, 13.0],
        to: [36.0, 41.0, 13.0, 13.0],
    },
];

const TAKES: &str = "openblocks.gui.autoextract";
const PICKAXE: &str = "minecraft:diamond_pickaxe";

/// In the order they stand.
pub const TABS: [Tab; 4] = [
    Tab::new(BLUE, PICKAXE, TAKES).with_flag(AUTO_TOOL),
    Tab::new(LIGHT_BLUE, "minecraft:enchanted_book", TAKES).with_flag(AUTO_MODIFIER),
    Tab::new(YELLOW, "minecraft:bucket", "openblocks.gui.autodrink").with_flag(AUTO_XP),
    Tab::new(GREEN, PICKAXE, "openblocks.gui.autoeject")
        .with_flag(AUTO_OUTPUT)
        .shining(),
];
/// The name each tab's sides are saved under.
pub const SETS: [&str; 4] = ["toolSides", "modifierSides", "xpSides", "outputSides"];
