//! The screen of `/dev/null` (`GuiDevNull`, `ContainerDevNull`) and its picture in a slot
//! (`ItemRendererDevNull`).

use crate::redstone::bigbutton_screen::Piece;

pub const SIZE: [f32; 2] = [176.0, 137.0];
pub const SLOT: [f32; 2] = [80.0, 22.0];
/// The player's first row; the hotbar is 58 below it.
pub const INVENTORY: [f32; 2] = [8.0, 55.0];

/// The frame under its one slot, bigger than the others (`GuiComponentPanel.bigSlot`).
pub const BIG_SLOT: Piece = Piece {
    from: [29.0, 20.0, 26.0, 26.0],
    to: [SLOT[0] - 5.0, SLOT[1] - 5.0, 26.0, 26.0],
};

/// At this depth the picture shows the overflow and nothing further in.
pub const TOO_DEEP: usize = 5;

/// The icon of what is in a `/dev/null` drawn at `at`, `size` wide: a sixteenth further in and
/// seven eighths as large.
pub fn within([x, y]: [f32; 2], size: f32) -> ([f32; 2], f32) {
    let inner = size * 0.875;
    let step = inner / 16.0;
    ([x + step, y + step], inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_big_frame_stands_around_its_slot() {
        assert_eq!(BIG_SLOT.to, [75.0, 17.0, 26.0, 26.0]);
    }

    #[test]
    fn pictures_shrink_towards_the_middle() {
        assert_eq!(within([10.0, 20.0], 16.0), ([10.875, 20.875], 14.0));
        let (_, second) = within([0.0; 2], 14.0);
        assert_eq!(second, 12.25);
    }
}
