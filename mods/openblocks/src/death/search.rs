//! Where a grave goes (`PlayerDeathHandler.findLocation`).

pub type Cell = [i32; 3];

/// The widest half of the cube that is searched: more would freeze the game.
const MOST: i32 = 32;

/// What the world says about a cell.
pub trait Ground {
    /// Loaded, the dead player may build there, and it is air or gives way to a block.
    fn is_free(&self, cell: Cell) -> bool;
    /// Loaded, the dead player may build there, and what is there can be broken and keeps nothing.
    fn can_be_broken(&self, cell: Cell) -> bool;
}

/// The settings `graves.*` that say where to look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    /// The side of the cube around the place of death.
    pub range: i32,
    /// Whether a block may go for a grave that finds no free cell.
    pub destructive: bool,
    pub lowest: i32,
    pub highest: i32,
}

impl Area {
    /// Within a level whose blocks begin at `bottom` and that is `height` high: the settings hold
    /// for every dimension, and the End begins far above the lowest grave of the overworld. The
    /// lowest cell of the level stays free for the dirt under the grave.
    pub fn within(self, bottom: i32, height: i32) -> Self {
        Self {
            lowest: self.lowest.max(bottom + 1),
            highest: self.highest.min(bottom + height - 1),
            ..self
        }
    }
}

/// The cells of the cube from its middle, the nearest first; of two as near, the one farther along
/// one axis.
fn order(half: i32) -> Vec<Cell> {
    let mut cells = Vec::new();
    for x in -half..=half {
        for y in -half..=half {
            cells.extend((-half..=half).map(|z| [x, y, z]));
        }
    }
    cells.sort_by_key(|cell| {
        let far = cell.map(i32::abs);
        (far.iter().sum::<i32>(), -far.into_iter().max().unwrap_or(0))
    });
    cells
}

/// The cell for the grave of one who died in `death`.
pub fn find(death: Cell, area: Area, ground: &impl Ground) -> Option<Cell> {
    let [x, y, z] = death;
    let y = y.max(area.lowest).min(area.highest);
    let cells: Vec<Cell> = order((area.range / 2).min(MOST))
        .into_iter()
        .map(|[dx, dy, dz]| [x.saturating_add(dx), y + dy, z.saturating_add(dz)])
        .filter(|&[_, y, _]| y <= area.highest && y >= area.lowest)
        .collect();
    let mut all = cells.iter().copied();
    all.find(|&cell| ground.is_free(cell)).or_else(|| {
        let mut all = cells.iter().copied().filter(|_| area.destructive);
        all.find(|&cell| ground.can_be_broken(cell))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Area = Area {
        range: 10,
        destructive: false,
        lowest: -58,
        highest: 313,
    };

    struct World<F, B>(F, B);

    impl<F: Fn(Cell) -> bool, B: Fn(Cell) -> bool> Ground for World<F, B> {
        fn is_free(&self, cell: Cell) -> bool {
            self.0(cell)
        }

        fn can_be_broken(&self, cell: Cell) -> bool {
            self.1(cell)
        }
    }

    fn free(fits: impl Fn(Cell) -> bool) -> impl Ground {
        World(fits, |_| panic!("a block was to go"))
    }

    #[test]
    fn the_nearest_cells_come_first() {
        let cells = order(5);
        assert_eq!(cells.len(), 1331);
        assert_eq!(cells[0], [0; 3]);
        let steps = |cell: &Cell| cell.iter().map(|v| v.abs()).sum::<i32>();
        assert!(cells[1..7].iter().all(|cell| steps(cell) == 1));
        // Two away along one axis before one away along two.
        assert!(cells[7..13].iter().all(|c| c.iter().any(|v| v.abs() == 2)));
        assert!(cells[13..25].iter().all(|c| c.iter().all(|v| v.abs() < 2)));
        assert_eq!(cells[1330].map(i32::abs), [5; 3]);
    }

    #[test]
    fn a_free_place_of_death_is_the_grave() {
        assert_eq!(find([7, 64, -9], AREA, &free(|_| true)), Some([7, 64, -9]));
    }

    #[test]
    fn a_death_outside_the_heights_starts_at_their_edge() {
        let any = || free(|_| true);
        assert_eq!(find([0, -90, 0], AREA, &any()), Some([0, -58, 0]));
        assert_eq!(find([0, 900, 0], AREA, &any()), Some([0, 313, 0]));
        let below = free(|[_, y, _]| y < -58);
        assert_eq!(find([0, -90, 0], AREA, &below), None);
        let above = free(|[_, y, _]| y > 313);
        assert_eq!(find([0, 900, 0], AREA, &above), None);
    }

    #[test]
    fn the_heights_are_those_of_the_level_where_it_is_lower() {
        let end = AREA.within(0, 256);
        assert_eq!((end.lowest, end.highest), (1, 255));
        let overworld = AREA.within(-64, 384);
        assert_eq!((overworld.lowest, overworld.highest), (-58, 313));
    }

    #[test]
    fn heights_that_leave_nothing_leave_no_grave() {
        let area = Area {
            lowest: 10,
            highest: 5,
            ..AREA
        };
        assert_eq!(find([0; 3], area, &free(|_| true)), None);
    }

    #[test]
    fn the_smallest_ranges_look_at_the_place_itself() {
        for range in [0, 1] {
            let area = Area { range, ..AREA };
            assert_eq!(find([1, 2, 3], area, &free(|_| true)), Some([1, 2, 3]));
            assert_eq!(find([1, 2, 3], area, &free(|c| c != [1, 2, 3])), None);
        }
    }

    #[test]
    fn an_absurd_range_does_not_freeze_the_game() {
        for range in [i32::MIN, i32::MAX] {
            let area = Area { range, ..AREA };
            assert_eq!(find([0; 3], area, &free(|_| false)), None);
        }
    }

    #[test]
    fn a_block_goes_only_where_the_setting_allows_it_and_no_cell_is_free() {
        let far = |cell| cell == [3, 60, 0];
        let near = |cell| cell == [1, 60, 0];
        let none = |_| false;
        let destructive = Area {
            destructive: true,
            ..AREA
        };
        let death = [0, 60, 0];
        assert_eq!(find(death, AREA, &World(none, near)), None);
        let found = find(death, destructive, &World(none, near));
        assert_eq!(found, Some([1, 60, 0]));
        let found = find(death, destructive, &World(far, near));
        assert_eq!(found, Some([3, 60, 0]));
        assert_eq!(find(death, destructive, &World(none, none)), None);
    }
}
