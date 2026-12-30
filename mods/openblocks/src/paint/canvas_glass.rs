//! The glass canvas (`BlockCanvasGlass`): a canvas over glass, made only by painting glass.

use super::canvas::GLASS;

/// `shouldSideBeRendered`: whether a glass canvas shows its side to a neighbour of that name.
pub fn shows_side_to(neighbour: &str) -> bool {
    neighbour != GLASS && neighbour != "minecraft:glass"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_no_side_towards_glass_and_its_like() {
        assert!(!shows_side_to("minecraft:glass"));
        assert!(!shows_side_to("openblocks:canvasglass"));
        for other in ["minecraft:air", "openblocks:canvas", "minecraft:stone"] {
            assert!(shows_side_to(other));
        }
    }
}
