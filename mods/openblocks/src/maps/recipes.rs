//! The two recipes of maps that look into the items (`MapCloneRecipe`, `MapResizeRecipe`).

use super::record::MAX_SCALE;

/// What lies in a cell of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Memory,
    /// An empty map of this scale.
    Empty(u8),
    /// A height map, and the scale of its record if there is one.
    Map(Option<u8>),
    Other,
}

/// Whether what lies in the grid makes a second copy of a height map: an empty map of the same
/// scale beside it, and nothing else. The original looks no further once it has seen both, and
/// eats what lies after them.
pub fn clones(cells: impl IntoIterator<Item = Cell>) -> bool {
    let cells: Vec<_> = cells.into_iter().collect();
    match cells[..] {
        [Cell::Empty(empty), Cell::Map(Some(map))] | [Cell::Map(Some(map)), Cell::Empty(empty)] => {
            empty == map
        }
        _ => false,
    }
}

/// The cell of the empty map that a grid makes one larger, and its new scale. As in the original
/// only the corners and the middle row are looked at: the memory above and below, which the recipe
/// shows, may be missing or anything else.
pub fn resizes(width: usize, cells: &[Option<Cell>]) -> Option<(usize, u8)> {
    if width != 3 || cells.len() != 9 || [0, 2, 6, 8].iter().any(|at| cells[*at].is_some()) {
        return None;
    }
    match cells[3..6] {
        [Some(Cell::Memory), Some(Cell::Empty(scale)), Some(Cell::Memory)] if scale < MAX_SCALE => {
            Some((4, scale + 1))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Cell::{Empty, Map, Memory, Other};

    #[test]
    fn an_empty_map_and_a_map_of_its_scale_make_a_copy() {
        assert!(clones([Empty(0), Map(Some(0))]));
        assert!(clones([Map(Some(3)), Empty(3)]));
        for not in [
            vec![Empty(1), Map(Some(0))],
            vec![Empty(0), Map(None)],
            vec![Map(Some(0))],
            vec![Map(Some(0)), Map(Some(0))],
            vec![Empty(0), Empty(0)],
            vec![Empty(0), Map(Some(0)), Other],
            vec![Empty(0), Map(Some(0)), Map(Some(0))],
            vec![],
        ] {
            assert!(!clones(not.clone()), "{not:?}");
        }
    }

    fn cross(top: Option<Cell>, middle: [Option<Cell>; 3]) -> Vec<Option<Cell>> {
        let mut cells = vec![None, top, None];
        cells.extend(middle);
        cells.extend([None, Some(Memory), None]);
        cells
    }

    #[test]
    fn memory_on_both_sides_makes_an_empty_map_larger() {
        for scale in 0..4 {
            let row = [Some(Memory), Some(Empty(scale)), Some(Memory)];
            assert_eq!(resizes(3, &cross(Some(Memory), row)), Some((4, scale + 1)));
            assert_eq!(resizes(3, &cross(None, row)), Some((4, scale + 1)));
        }
        let largest = [Some(Memory), Some(Empty(4)), Some(Memory)];
        assert_eq!(resizes(3, &cross(Some(Memory), largest)), None);
        let of_a_map = [Some(Memory), Some(Map(Some(0))), Some(Memory)];
        assert_eq!(resizes(3, &cross(Some(Memory), of_a_map)), None);
        let one_side = [Some(Memory), Some(Empty(0)), None];
        assert_eq!(resizes(3, &cross(Some(Memory), one_side)), None);
    }

    #[test]
    fn the_corners_are_empty_and_the_grid_is_the_large_one() {
        let row = [Some(Memory), Some(Empty(0)), Some(Memory)];
        for corner in [0, 2, 6, 8] {
            let mut cells = cross(Some(Memory), row);
            cells[corner] = Some(Memory);
            assert_eq!(resizes(3, &cells), None);
        }
        assert_eq!(
            resizes(2, &[Some(Memory), Some(Empty(0)), Some(Memory), None]),
            None
        );
        let standing = [
            None,
            Some(Memory),
            None,
            None,
            Some(Empty(0)),
            None,
            None,
            Some(Memory),
            None,
        ];
        assert_eq!(resizes(3, &standing), None);
    }
}
