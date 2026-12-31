use crate::paint::canvas::is_canvas;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    Always,
    Standing,
    Dye,
    Flag,
    PaintCan,
    Canvas,
    Tank,
}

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
