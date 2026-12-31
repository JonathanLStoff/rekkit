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

/// A pressed button or plate comes up: nothing would let it go where it is put down.
pub fn released(name: &str, value: &str) -> Option<&'static str> {
    match (name, value) {
        ("powered", "true") => Some("false"),
        ("power", power) if power != "0" => Some("0"),
        _ => None,
    }
}

/// A stack a block is when it cannot be put down.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// None for the block's own item.
    pub item: Option<String>,
    pub count: u32,
    /// So much of a cake is eaten.
    pub bites: Option<String>,
}

/// What the block `id` drops as: all that was put together to make it, and no more.
pub fn pieces<'a>(id: &str, property: impl Fn(&str) -> Option<&'a str>) -> Vec<Piece> {
    let own = Piece {
        item: None,
        count: 1,
        bites: None,
    };
    let other = |item: String| Piece {
        item: Some(item),
        ..own.clone()
    };
    if let Some(candle) = id.strip_suffix("_cake").filter(|id| id.ends_with("candle")) {
        // It has no item of its own.
        return vec![other("minecraft:cake".into()), other(candle.into())];
    }
    let count = if property("type") == Some("double") {
        2
    } else {
        let layers = property("layers").and_then(|layers| layers.parse().ok());
        layers.unwrap_or(1)
    };
    let bites = property("bites").filter(|&bites| bites != "0");
    vec![Piece {
        count,
        bites: bites.map(str::to_owned),
        ..own
    }]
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

    #[test]
    fn a_pressed_button_comes_up() {
        assert_eq!(released("powered", "true"), Some("false"));
        assert_eq!(released("power", "7"), Some("0"));
        assert_eq!(released("power", "0"), None);
        assert_eq!(released("facing", "north"), None);
    }

    #[test]
    fn drops_as_all_it_was_made_of() {
        let made = |id, name: &'static str, value: &'static str| {
            pieces(id, |asked| (asked == name).then_some(value))
        };
        let one = Piece {
            item: None,
            count: 1,
            bites: None,
        };
        assert_eq!(made("minecraft:stone", "", ""), std::slice::from_ref(&one));
        assert_eq!(
            made("minecraft:oak_slab", "type", "top"),
            std::slice::from_ref(&one)
        );
        assert_eq!(made("other:slab", "type", "double")[0].count, 2);
        assert_eq!(made("minecraft:snow", "layers", "8")[0].count, 8);
        assert_eq!(
            made("minecraft:cake", "bites", "0"),
            std::slice::from_ref(&one)
        );
        let cut = made("minecraft:cake", "bites", "3");
        assert_eq!(cut[0].bites.as_deref(), Some("3"));
        let items = made("minecraft:red_candle_cake", "lit", "false");
        let items: Vec<_> = items.iter().filter_map(|it| it.item.as_deref()).collect();
        assert_eq!(items, ["minecraft:cake", "minecraft:red_candle"]);
    }
}
