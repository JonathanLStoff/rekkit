//! A block out of the world with all it holds (`EntityMountedBlock`, `EntityBlock`): where it is
//! put down, and what it is when it cannot be.

/// Its size as an entity, before its block's own height is known.
pub const SIZE: f64 = 0.925;
/// Lower than this it is gone, and what it holds with it.
pub const VOID: f64 = -500.0;
/// So far over its feet it drops what it was.
pub const DROP: f64 = 0.1;

/// Its own cell first, then those around it: up, north, south, west, east, down.
const CELLS: [[i32; 3]; 7] = [
    [0, 0, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
    [0, -1, 0],
];

pub fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|c| c.floor() as i32)
}

/// Where a block at `at` can be put down, the best first.
pub fn cells(at: [f64; 3]) -> [[i32; 3]; 7] {
    let own = cell(at);
    CELLS.map(|way| std::array::from_fn(|i| own[i].saturating_add(way[i])))
}

/// How high the block's highest part is; one that nobody runs into is as high as its cell.
pub fn height(collision: &[[f64; 6]]) -> f64 {
    let top = collision.iter().map(|part| part[4]).fold(0.0, f64::max);
    if top > 0.0 {
        top.min(1.0)
    } else {
        1.0
    }
}

/// The cells its box reaches into.
pub fn touches(at: [f64; 3], height: f64) -> impl Iterator<Item = [i32; 3]> {
    const EDGE: f64 = 0.001;
    let half = SIZE / 2.0 - EDGE;
    let [x, y, z] = at;
    let low = cell([x - half, y + EDGE, z - half]);
    let high = cell([x + half, y + height - EDGE, z + half]);
    (low[0]..=high[0]).flat_map(move |x| {
        (low[1]..=high[1]).flat_map(move |y| (low[2]..=high[2]).map(move |z| [x, y, z]))
    })
}

/// The properties a block changes when it leaves its place: half of a double chest is a whole
/// one, and a block that stood in water is dry.
pub fn alone(name: &str, value: &str) -> Option<&'static str> {
    match (name, value) {
        // Slabs have a `type` as well, but never these.
        ("type", "left" | "right") => Some("single"),
        ("waterlogged", "true") => Some("false"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_own_cell_comes_first_and_the_one_below_last() {
        let cells = cells([1.5, 64.05, -0.5]);
        assert_eq!(cells[0], [1, 64, -1]);
        assert_eq!(cells[1], [1, 65, -1]);
        assert_eq!(cells[2], [1, 64, -2]);
        assert_eq!(cells[3], [1, 64, 0]);
        assert_eq!(cells[4], [0, 64, -1]);
        assert_eq!(cells[5], [2, 64, -1]);
        assert_eq!(cells[6], [1, 63, -1]);
    }

    #[test]
    fn is_as_high_as_its_block() {
        assert_eq!(height(&[[0.0, 0.0, 0.0, 1.0, 0.875, 1.0]]), 0.875);
        assert_eq!(height(&[[0.0, 0.0, 0.0, 1.0, 1.5, 1.0]]), 1.0);
        assert_eq!(height(&[]), 1.0);
    }

    #[test]
    fn reaches_into_the_cells_of_its_box() {
        let one: Vec<_> = touches([0.5, 0.0, 0.5], 1.0).collect();
        assert_eq!(one, [[0, 0, 0]]);
        assert_eq!(touches([0.5, 0.05, 0.5], 1.0).count(), 2);
        assert_eq!(touches([1.0, 0.5, 1.0], 1.0).count(), 8);
    }

    #[test]
    fn a_half_chest_is_whole_and_a_wet_block_dry() {
        assert_eq!(alone("type", "left"), Some("single"));
        assert_eq!(alone("type", "top"), None);
        assert_eq!(alone("waterlogged", "true"), Some("false"));
        assert_eq!(alone("facing", "north"), None);
    }
}
