//! The epic eraser (`ItemEpicEraser`, `EpicEraserRecipe`): it takes the history off an item.

/// How often it can be crafted with.
pub const CRAFTS: i32 = 15;

/// The damage it comes out of the grid with; None when that was its last craft.
pub fn worn(damage: i32) -> Option<i32> {
    (damage < CRAFTS - 1).then_some(damage.max(0) + 1)
}

/// What one filled cell of the grid holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Eraser,
    /// Something with a history.
    Lore,
    Other,
}

/// Which of the filled cells is wiped: the one with a history beside one eraser.
pub fn wiped(cells: &[Cell]) -> Option<usize> {
    match cells {
        [Cell::Eraser, Cell::Lore] => Some(1),
        [Cell::Lore, Cell::Eraser] => Some(0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifteen_crafts() {
        let mut damage = Some(0);
        let mut crafts = 0;
        while let Some(now) = damage {
            damage = worn(now);
            crafts += 1;
        }
        assert_eq!(crafts, CRAFTS);
    }

    #[test]
    fn one_eraser_and_one_history() {
        use Cell::{Eraser, Lore, Other};
        assert_eq!(wiped(&[Eraser, Lore]), Some(1));
        assert_eq!(wiped(&[Lore, Eraser]), Some(0));
        for cells in [
            &[][..],
            &[Eraser],
            &[Lore],
            &[Eraser, Eraser],
            &[Lore, Lore],
            &[Eraser, Eraser, Lore],
            &[Eraser, Lore, Lore],
            &[Eraser, Lore, Other],
            &[Eraser, Other],
        ] {
            assert_eq!(wiped(cells), None, "{cells:?}");
        }
    }
}
