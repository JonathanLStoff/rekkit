//! How a builder guide builds (`TileEntityBuilderGuide`): which cells a click fills, and the trail
//! of sparks to the block it placed.

/// What a click with a block in the hand does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build {
    /// Every cell of the shape becomes the block, whatever is there, and costs nothing.
    Fill,
    /// The first empty cell gets the block as if the player had placed it.
    One,
}

/// None while it has no power: it only builds with it, whatever `guide.redstoneSensitivity` is.
pub fn build(active: bool, creative: bool, obsidian_above: bool) -> Option<Build> {
    active.then_some(if creative && obsidian_above {
        Build::Fill
    } else {
        Build::One
    })
}

/// How many sparks of each kind a cell of the trail gets.
pub const SPARKS: usize = 5;
/// How far from the middle of its cell a spark is, at most and only upwards on each axis.
const SCATTER: f64 = 0.3;

/// Where a spark appears in a cell, with three rolls from 0 to 1.
pub fn spark(cell: [i32; 3], rolls: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| f64::from(cell[i]) + 0.5 + SCATTER * rolls[i])
}

/// The cells of the straight line between two cells, both included (`GeometryUtils.line3D`).
pub fn line(from: [i32; 3], to: [i32; 3]) -> Vec<[i32; 3]> {
    let way: [i32; 3] = std::array::from_fn(|i| to[i] - from[i]);
    let twice = way.map(|v| v.abs() * 2);
    // The longest axis goes on at each step; of equal ones the first.
    let lead = (0..3).rev().max_by_key(|i| twice[*i]).unwrap_or(0);
    let mut owed = twice.map(|v| v - twice[lead] / 2);
    let mut at = from;
    let mut cells = vec![at];
    while at[lead] != to[lead] {
        for i in (0..3).filter(|i| *i != lead) {
            if owed[i] >= 0 {
                at[i] += way[i].signum();
                owed[i] -= twice[lead];
            }
            owed[i] += twice[i];
        }
        at[lead] += way[lead].signum();
        cells.push(at);
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_builds_with_power_only() {
        assert_eq!(build(false, true, true), None);
        assert_eq!(build(true, true, true), Some(Build::Fill));
        assert_eq!(build(true, true, false), Some(Build::One));
        assert_eq!(build(true, false, true), Some(Build::One));
    }

    #[test]
    fn the_trail_reaches_its_cell_in_every_direction() {
        for to in [[5, 2, -3], [-1, 9, 9], [0, 0, 0], [-4, -4, -4], [1, 0, 7]] {
            let from = [10, 64, -20];
            let end: [i32; 3] = std::array::from_fn(|i| from[i] + to[i]);
            let cells = line(from, end);
            let longest = to.iter().map(|v: &i32| v.unsigned_abs() as usize).max();
            assert_eq!(cells.len() - 1, longest.unwrap());
            assert_eq!((cells[0], cells[cells.len() - 1]), (from, end));
            for pair in cells.windows(2) {
                assert!((0..3).all(|i| (pair[0][i] - pair[1][i]).abs() <= 1));
            }
        }
    }

    #[test]
    fn a_spark_is_beside_the_middle() {
        assert_eq!(spark([1, 2, 3], [0.0; 3]), [1.5, 2.5, 3.5]);
        assert_eq!(spark([0, 0, 0], [1.0; 3]), [0.8; 3]);
    }
}
