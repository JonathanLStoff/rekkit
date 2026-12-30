//! What a casting wand makes of blocks in the world, besides the altar and the worktable: the prices, and the
//! shapes of the infernal furnace and the node magnet (`WandManager`).

use crate::bellows::Facing;
use crate::crystal_core::{self, PILLARS};
use crate::infernal_furnace;

type Pos = [i32; 3];

pub const CRUCIBLE_VIS: i32 = 25;
pub const BOOK_VIS: i32 = 25;
pub const FURNACE_VIS: i32 = 100;
pub const MAGNET_VIS: i32 = 300;

pub const FURNACE_RESEARCH: &str = "INFERNALFURNACE";
pub const MAGNET_RESEARCH: &str = "CRYSTALCORE";

/// The colour of the sparkles on a new book, and on each part of a new furnace.
pub const BOOK_SPARKLE: i8 = 0;
pub const FURNACE_SPARKLE: i8 = 4;

pub const BOOK: &str = "thaumrust_3:thaumonomicon";
const TOTEM: &str = "thaumrust_3:obsidian_totem";

/// What a casting wand can make of a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Make {
    Book,
    Crucible,
    Furnace,
    Magnet,
}

impl Make {
    /// What the block clicked may become or be a part of.
    pub fn of(block: &str) -> Option<Self> {
        match block {
            "minecraft:bookshelf" => Some(Self::Book),
            "minecraft:cauldron"
            | "minecraft:water_cauldron"
            | "minecraft:lava_cauldron"
            | "minecraft:powder_snow_cauldron" => Some(Self::Crucible),
            "minecraft:obsidian" | "minecraft:nether_bricks" | "minecraft:iron_bars" => {
                Some(Self::Furnace)
            }
            TOTEM | crystal_core::BLOCK => Some(Self::Magnet),
            _ => None,
        }
    }

    pub fn vis(self) -> i32 {
        match self {
            Self::Book => BOOK_VIS,
            Self::Crucible => CRUCIBLE_VIS,
            Self::Furnace => FURNACE_VIS,
            Self::Magnet => MAGNET_VIS,
        }
    }

    pub fn research(self) -> Option<&'static str> {
        match self {
            Self::Book | Self::Crucible => None,
            Self::Furnace => Some(FURNACE_RESEARCH),
            Self::Magnet => Some(MAGNET_RESEARCH),
        }
    }
}

/// What stands at a place, as far as the shapes care.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Air,
    Brick,
    Obsidian,
    Bars,
    /// A source of lava; flowing lava does not count.
    Lava,
    Totem,
    Core,
    Other,
}

impl Cell {
    /// `source` is asked for lava only.
    pub fn of(block: &str, source: impl FnOnce() -> bool) -> Self {
        match block {
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Self::Air,
            "minecraft:nether_bricks" => Self::Brick,
            "minecraft:obsidian" => Self::Obsidian,
            "minecraft:iron_bars" => Self::Bars,
            "minecraft:lava" if source() => Self::Lava,
            TOTEM => Self::Totem,
            crystal_core::BLOCK => Self::Core,
            _ => Self::Other,
        }
    }
}

/// The lowest north-west corners of the 3x3x3 cubes that hold `pos`, in the order they are tried.
pub fn cubes([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    (x - 2..=x)
        .flat_map(move |x| (y - 2..=y).flat_map(move |y| (z - 2..=z).map(move |z| [x, y, z])))
}

/// The places in a cube, seen from its corner: layer by layer from below, each row by row from the north-west.
fn places() -> impl Iterator<Item = Pos> {
    (0..3).flat_map(|y| (0..3).flat_map(move |z| (0..3).map(move |x| [x, y, z])))
}

fn add(a: Pos, b: Pos) -> Pos {
    std::array::from_fn(|i| a[i] + b[i])
}

/// The side the bars are on, if the cube at `first` is an unlit infernal furnace: nether brick in the edges'
/// corners, obsidian between them, lava in the middle, nothing above it, and bars for one obsidian around it.
pub fn furnace_front(first: Pos, look: impl Fn(Pos) -> Cell) -> Option<Facing> {
    let mut front = None;
    for at in places() {
        let [x, y, z] = at;
        let needed = match (x, y, z) {
            (1, 2, 1) => Cell::Air,
            (1, 1, 1) => Cell::Lava,
            (1, _, _) | (_, _, 1) => Cell::Obsidian,
            _ => Cell::Brick,
        };
        let found = look(add(first, at));
        if found == needed {
            continue;
        }
        let instead = y == 1 && needed == Cell::Obsidian && found == Cell::Bars && front.is_none();
        if !instead {
            return None;
        }
        front = Facing::ALL
            .into_iter()
            .find(|side| side.from([1, 1, 1], 1) == at);
    }
    front
}

/// The 26 parts of the furnace at `first` with the state of each. The place above the lava stays open.
pub fn furnace_parts(first: Pos, front: Facing) -> Vec<(Pos, String)> {
    let bars = front.from([1, 1, 1], 1);
    places()
        .filter(|at| *at != [1, 2, 1])
        .map(|at| {
            let [x, y, z] = at;
            let part = if at == [1, 1, 1] {
                infernal_furnace::HEART.to_string()
            } else if at == bars {
                infernal_furnace::BARS.to_string()
            } else {
                (1 + x + 3 * z).to_string()
            };
            let level = ["bottom", "middle", "top"][y as usize];
            let block = infernal_furnace::BLOCK;
            let front = front.name();
            let state = format!("{block}[part={part},level={level},front={front}]");
            (add(first, at), state)
        })
        .collect()
}

/// Where the core is, if the cube at `first` is a node magnet: the core in the middle of the top, a pillar of two
/// totems under each corner, and nothing else at all.
pub fn magnet_core(first: Pos, look: impl Fn(Pos) -> Cell) -> Option<Pos> {
    let core = add(first, [1, 2, 1]);
    let whole = places().all(|at| {
        let from_core = add(at, [-1, -2, -1]);
        let needed = if from_core == [0, 0, 0] {
            Cell::Core
        } else if PILLARS.contains(&from_core) {
            Cell::Totem
        } else {
            Cell::Air
        };
        look(add(first, at)) == needed
    });
    whole.then_some(core)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const FIRST: Pos = [-4, 60, 9];

    fn look(world: &HashMap<Pos, Cell>) -> impl Fn(Pos) -> Cell + '_ {
        |pos| world.get(&pos).copied().unwrap_or(Cell::Air)
    }

    /// Layers from below, each from the north.
    fn build(layers: [[&str; 3]; 3]) -> HashMap<Pos, Cell> {
        let mut world = HashMap::new();
        for (y, layer) in (0..).zip(layers) {
            for (z, row) in (0..).zip(layer) {
                for (x, cell) in (0..).zip(row.chars()) {
                    let cell = match cell {
                        'N' => Cell::Brick,
                        'O' => Cell::Obsidian,
                        'B' => Cell::Bars,
                        'L' => Cell::Lava,
                        'T' => Cell::Totem,
                        'C' => Cell::Core,
                        _ => continue,
                    };
                    world.insert(add(FIRST, [x, y, z]), cell);
                }
            }
        }
        world
    }

    const BOTTOM: [&str; 3] = ["NON", "OOO", "NON"];
    const TOP: [&str; 3] = ["NON", "O O", "NON"];

    fn furnace(middle: [&str; 3]) -> HashMap<Pos, Cell> {
        build([BOTTOM, middle, TOP])
    }

    #[test]
    fn a_furnace_fits_with_its_bars_on_any_one_side() {
        for (middle, front) in [
            (["NBN", "OLO", "NON"], Facing::North),
            (["NON", "OLO", "NBN"], Facing::South),
            (["NON", "BLO", "NON"], Facing::West),
            (["NON", "OLB", "NON"], Facing::East),
        ] {
            let found = furnace_front(FIRST, look(&furnace(middle)));
            assert_eq!(found, Some(front));
        }
    }

    #[test]
    fn a_wrong_furnace_does_not_fit() {
        for middle in [
            ["NON", "OLO", "NON"],
            ["NBN", "OLB", "NON"],
            ["BON", "OLO", "NON"],
            ["NBN", "O O", "NON"],
            [" BN", "OLO", "NON"],
        ] {
            let found = furnace_front(FIRST, look(&furnace(middle)));
            assert_eq!(found, None, "{middle:?}");
        }
        let good = ["NBN", "OLO", "NON"];
        // Bars belong in the middle layer, and the top must be open.
        let low = build([["NBN", "OOO", "NON"], ["NON", "OLO", "NON"], TOP]);
        assert_eq!(furnace_front(FIRST, look(&low)), None);
        let closed = build([BOTTOM, good, BOTTOM]);
        assert_eq!(furnace_front(FIRST, look(&closed)), None);
    }

    #[test]
    fn flowing_lava_is_none() {
        assert_eq!(Cell::of("minecraft:lava", || true), Cell::Lava);
        assert_eq!(Cell::of("minecraft:lava", || false), Cell::Other);
    }

    #[test]
    fn a_furnace_has_26_parts_numbered_from_the_north_west() {
        let parts: HashMap<Pos, String> =
            furnace_parts([0, 0, 0], Facing::West).into_iter().collect();
        assert_eq!(parts.len(), 26);
        assert!(!parts.contains_key(&[1, 2, 1]));
        let state = |part, level| {
            format!("thaumrust_3:infernal_furnace[part={part},level={level},front=west]")
        };
        assert_eq!(parts[&[0, 0, 0]], state(1, "bottom"));
        assert_eq!(parts[&[2, 0, 0]], state(3, "bottom"));
        assert_eq!(parts[&[1, 0, 1]], state(5, "bottom"));
        assert_eq!(parts[&[1, 1, 1]], state(0, "middle"));
        assert_eq!(parts[&[0, 1, 1]], state(10, "middle"));
        assert_eq!(parts[&[2, 2, 2]], state(9, "top"));
    }

    const PILLAR: [&str; 3] = ["T T", "   ", "T T"];

    #[test]
    fn a_magnet_is_a_core_over_four_pillars_and_nothing_else() {
        let whole = build([PILLAR, PILLAR, ["   ", " C ", "   "]]);
        let core = add(FIRST, [1, 2, 1]);
        assert_eq!(magnet_core(FIRST, look(&whole)), Some(core));

        let mut cluttered = whole.clone();
        cluttered.insert(add(FIRST, [1, 0, 1]), Cell::Other);
        assert_eq!(magnet_core(FIRST, look(&cluttered)), None);

        let mut short = whole;
        short.remove(&add(FIRST, [2, 0, 2]));
        assert_eq!(magnet_core(FIRST, look(&short)), None);
    }

    #[test]
    fn every_cube_with_the_block_is_tried_once() {
        let tried: Vec<Pos> = cubes([5, 6, 7]).collect();
        assert_eq!(tried.len(), 27);
        assert_eq!(tried[0], [3, 4, 5]);
        assert_eq!(tried[1], [3, 4, 6]);
        assert_eq!(tried[26], [5, 6, 7]);
    }

    #[test]
    fn what_each_costs_and_needs() {
        let of = |block| Make::of(block).map(|make| (make.vis(), make.research()));
        assert_eq!(of("minecraft:bookshelf"), Some((25, None)));
        assert_eq!(of("minecraft:water_cauldron"), Some((25, None)));
        assert_eq!(
            of("minecraft:iron_bars"),
            Some((100, Some("INFERNALFURNACE")))
        );
        assert_eq!(of(crystal_core::BLOCK), Some((300, Some("CRYSTALCORE"))));
        assert_eq!(of("minecraft:chiseled_bookshelf"), None);
    }
}
