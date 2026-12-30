//! The altar's shape: a flat 2x2 of arcane stone that a wand makes into four parts, and when it falls apart.

use super::OUTPUT;

/// The unformed block.
pub const STONE: &str = "thaumrust_3:arcane_stone_block";
/// The formed one, all four parts of it.
pub const ALTAR: &str = "thaumrust_3:infusion_altar";
/// The altar's block state property that says which part it is.
pub const PART: &str = "part";
/// The research without which a wand does nothing to the stones.
pub const RESEARCH: &str = "MAGBLOCK";
/// What forming costs, before any discount.
pub const VIS: i32 = 25;

/// Sound and volume of a part turning back.
pub const FIZZ: (&str, f32) = ("minecraft:block.fire.extinguish", 0.5);
/// Puffs of large smoke from a part turning back.
pub const SMOKE: usize = 8;

type Pos = [i32; 3];

/// One of the four parts. The north-west one holds the slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
}

impl Part {
    pub const ALL: [Self; 4] = [
        Self::NorthWest,
        Self::NorthEast,
        Self::SouthWest,
        Self::SouthEast,
    ];

    /// The value of the state property.
    pub fn name(self) -> &'static str {
        match self {
            Self::NorthWest => "1",
            Self::NorthEast => "2",
            Self::SouthWest => "3",
            Self::SouthEast => "4",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.name() == name)
    }

    /// Steps east and south from the north-west part.
    fn offset(self) -> [i32; 2] {
        match self {
            Self::NorthWest => [0, 0],
            Self::NorthEast => [1, 0],
            Self::SouthWest => [0, 1],
            Self::SouthEast => [1, 1],
        }
    }

    /// Where this part is in the altar whose north-west part is at `first`.
    pub fn at(self, first: Pos) -> Pos {
        let [dx, dz] = self.offset();
        [first[0] + dx, first[1], first[2] + dz]
    }

    /// The north-west part's place, for this part at `pos`.
    pub fn first(self, pos: Pos) -> Pos {
        let [dx, dz] = self.offset();
        [pos[0] - dx, pos[1], pos[2] - dz]
    }

    /// The altar's state as `/setblock` writes it.
    pub fn state(self) -> String {
        format!("{ALTAR}[{PART}={}]", self.name())
    }
}

/// The north-west corners of the squares that a wand on `clicked` tries, in this order
/// (`createInfusionWorkbench`).
pub fn squares([x, y, z]: Pos) -> [Pos; 4] {
    [[x - 1, y, z - 1], [x - 1, y, z], [x, y, z - 1], [x, y, z]]
}

/// Whether all four of the square are unformed stones (`fitInfusionWorkbench`).
pub fn fits(first: Pos, stone: impl Fn(Pos) -> bool) -> bool {
    Part::ALL.iter().all(|part| stone(part.at(first)))
}

/// What stands at a place of the altar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Part(Part),
    Other,
    /// Not loaded: no reason to fall apart.
    Unknown,
}

/// Whether `part` at `pos` still has its three others.
pub fn stands(part: Part, pos: Pos, cell: impl Fn(Pos) -> Cell) -> bool {
    let first = part.first(pos);
    Part::ALL
        .into_iter()
        .filter(|other| *other != part)
        .all(|other| match cell(other.at(first)) {
            Cell::Part(found) => found == other,
            Cell::Other => false,
            Cell::Unknown => true,
        })
}

/// What the north-west part throws out of its slots: the grid and the wand, not the result.
pub fn thrown<T: Clone>(slots: &[Option<T>]) -> Vec<T> {
    slots
        .iter()
        .enumerate()
        .filter(|(slot, _)| *slot != OUTPUT)
        .filter_map(|(_, stack)| stack.clone())
        .collect()
}

/// The pitch of the fizz, from two draws of 0 to 1.
pub fn fizz_pitch([up, down]: [f32; 2]) -> f32 {
    2.6 + (up - down) * 0.8
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const FIRST: Pos = [-1, 64, 7];

    fn altar() -> HashMap<Pos, Part> {
        Part::ALL.map(|part| (part.at(FIRST), part)).into()
    }

    fn look(world: &HashMap<Pos, Part>, pos: Pos) -> Cell {
        world
            .get(&pos)
            .map_or(Cell::Other, |part| Cell::Part(*part))
    }

    #[test]
    fn every_part_finds_the_first() {
        for part in Part::ALL {
            assert_eq!(part.first(part.at(FIRST)), FIRST);
            assert_eq!(Part::from_name(part.name()), Some(part));
        }
        assert_eq!(Part::SouthWest.at(FIRST), [-1, 64, 8]);
        assert_eq!(Part::NorthEast.at(FIRST), [0, 64, 7]);
        assert_eq!(Part::from_name("5"), None);
        assert_eq!(
            Part::SouthEast.state(),
            "thaumrust_3:infusion_altar[part=4]"
        );
    }

    #[test]
    fn the_north_west_square_goes_first_then_the_south_west_one() {
        // The middle of a 3x3.
        let stone = |[x, y, z]: Pos| (0..3).contains(&x) && y == 0 && (0..3).contains(&z);
        let made = |stone: &dyn Fn(Pos) -> bool| {
            squares([1, 0, 1])
                .into_iter()
                .find(|first| fits(*first, stone))
        };
        assert_eq!(made(&stone), Some([0, 0, 0]));
        let without_corner = |pos: Pos| stone(pos) && pos != [0, 0, 0];
        assert_eq!(made(&without_corner), Some([0, 0, 1]));
    }

    #[test]
    fn any_of_the_four_stones_will_do_but_not_three_nor_a_wall() {
        let square = |pos: Pos| Part::ALL.iter().any(|part| part.at(FIRST) == pos);
        for part in Part::ALL {
            let clicked = part.at(FIRST);
            let found = squares(clicked).into_iter().find(|at| fits(*at, square));
            assert_eq!(found, Some(FIRST));
            let three = |pos| square(pos) && pos != clicked;
            assert!(!fits(FIRST, three));
        }
        let wall = |[x, y, z]: Pos| (0..2).contains(&x) && (0..2).contains(&y) && z == 0;
        assert!(!squares([0, 0, 0]).into_iter().any(|at| fits(at, wall)));
    }

    #[test]
    fn it_falls_apart_when_any_other_part_is_gone_or_wrong() {
        let whole = altar();
        for part in Part::ALL {
            let pos = part.at(FIRST);
            assert!(stands(part, pos, |at| look(&whole, at)));
            for gone in Part::ALL.into_iter().filter(|gone| *gone != part) {
                let mut broken = whole.clone();
                broken.remove(&gone.at(FIRST));
                assert!(!stands(part, pos, |at| look(&broken, at)));
                broken.insert(gone.at(FIRST), part);
                assert!(!stands(part, pos, |at| look(&broken, at)));
                let unloaded = |at| {
                    if at == gone.at(FIRST) {
                        Cell::Unknown
                    } else {
                        look(&whole, at)
                    }
                };
                assert!(stands(part, pos, unloaded));
            }
        }
    }

    /// Neighbours hear only of what touches them, so the far corner goes last.
    #[test]
    fn whichever_part_is_mined_all_others_turn_back() {
        for mined in Part::ALL {
            let mut world = altar();
            world.remove(&mined.at(FIRST));
            let mut told = vec![mined.at(FIRST)];
            while let Some([x, y, z]) = told.pop() {
                for next in [[x - 1, y, z], [x + 1, y, z], [x, y, z - 1], [x, y, z + 1]] {
                    let part = world.get(&next).copied();
                    if part.is_some_and(|part| !stands(part, next, |at| look(&world, at))) {
                        world.remove(&next);
                        told.push(next);
                    }
                }
            }
            assert!(world.is_empty(), "{mined:?}: {world:?}");
        }
    }

    #[test]
    fn the_grid_and_the_wand_are_thrown_out_but_not_the_result() {
        let slots: Vec<Option<usize>> = (0..11).map(Some).collect();
        assert_eq!(thrown(&slots), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        let mut only_result = vec![None; 11];
        only_result[OUTPUT] = Some(1);
        assert!(thrown(&only_result).is_empty());
        assert!(thrown::<usize>(&[]).is_empty());
    }

    #[test]
    fn the_fizz_is_as_high_as_the_originals() {
        assert!((fizz_pitch([0.5, 0.5]) - 2.6).abs() < 1e-6);
        assert!((fizz_pitch([1.0, 0.0]) - 3.4).abs() < 1e-6);
    }
}
