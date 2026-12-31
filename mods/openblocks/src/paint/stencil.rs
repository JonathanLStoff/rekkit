//! The stencil (`ItemStencil`): what a click with one does.

use super::canvas::{canvas_for, is_canvas};
use super::layers::Stencil;

/// Whether a click with a stencil of this kind on `block` is taken, also where it changes nothing:
/// on a canvas, and on what becomes one. One of no pattern is never taken.
pub fn takes(kind: u32, block: &str) -> bool {
    Stencil::of_number(kind).is_some() && (is_canvas(block) || canvas_for(block).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_counts_on_a_canvas_and_on_what_can_be_painted() {
        assert!(takes(0, "openblocks:canvas"));
        assert!(takes(14, "openblocks:canvasglass"));
        assert!(takes(1, "minecraft:stone"));
        assert!(!takes(1, "minecraft:oak_stairs"));
        assert!(!takes(15, "openblocks:canvas"));
        assert!(!takes(u32::MAX, "minecraft:stone"));
    }
}
