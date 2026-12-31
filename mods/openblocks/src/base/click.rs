//! Which clicks with the main hand end at one of the mod's blocks (`onBlockActivated` that gives
//! true, or does something), so that nothing is left for the off hand. The original's game has none.

use crate::paint::canvas::is_canvas;

/// What decides whether a block takes a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    Always,
    /// Its screen opens, but not for one who sneaks.
    Standing,
    /// It takes a dye's colour.
    Dye,
    /// It turns, and leaves the click to an item in the hand; others spend it.
    Flag,
    /// A brush dips into it, and an empty one goes with any click.
    PaintCan,
    /// Its stencil turns or comes off.
    Canvas,
    /// It fills a bucket or takes one's fluid, and an empty hand drinks from it.
    Tank,
}

/// None for a block that does nothing when it is clicked.
pub fn takes(block: &str) -> Option<Takes> {
    if is_canvas(block) {
        return Some(Takes::Canvas);
    }
    Some(match block.strip_prefix("openblocks:")? {
        "guide" | "builder_guide" | "bigbutton" | "bear_trap" | "grave" | "trophy" => Takes::Always,
        "autoanvil"
        | "autoenchantmenttable"
        | "block_placer"
        | "donation_station"
        | "drawingtable"
        | "item_dropper"
        | "paintmixer"
        | "projector"
        | "sprinkler"
        | "vacuumhopper"
        | "xpbottler" => Takes::Standing,
        "elevator" | "elevator_rotating" => Takes::Dye,
        "flag" => Takes::Flag,
        "paintcan" => Takes::PaintCan,
        "tank" => Takes::Tank,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_that_does_nothing_leaves_the_click() {
        for block in [
            "openblocks:heal",
            "openblocks:cannon",
            "minecraft:chest",
            "guide",
        ] {
            assert_eq!(takes(block), None);
        }
    }

    #[test]
    fn each_kind_of_block_has_its_rule() {
        assert_eq!(takes("openblocks:builder_guide"), Some(Takes::Always));
        assert_eq!(takes("openblocks:paintmixer"), Some(Takes::Standing));
        for canvas in ["openblocks:canvas", "openblocks:canvasglass"] {
            assert_eq!(takes(canvas), Some(Takes::Canvas));
        }
    }
}
