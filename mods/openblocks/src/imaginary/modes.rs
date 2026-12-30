//! The eight ways a pencil or crayon places (`ItemImaginary.PlacementMode`), what each costs and what
//! a placement leaves of the item. Bad saved data is bounded here: the original crashed on it.

use super::block_entity::Shape;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Block,
    Panel,
    HalfPanel,
    Stairs,
    InvertedBlock,
    InvertedPanel,
    InvertedHalfPanel,
    InvertedStairs,
}

impl Mode {
    /// In the order of their numbers.
    pub const ALL: [Self; 8] = [
        Self::Block,
        Self::Panel,
        Self::HalfPanel,
        Self::Stairs,
        Self::InvertedBlock,
        Self::InvertedPanel,
        Self::InvertedHalfPanel,
        Self::InvertedStairs,
    ];

    /// The mode of a saved `Mode`; a number there is no mode for is the first one.
    pub fn of(number: i64) -> Self {
        let mode = usize::try_from(number).ok().and_then(|n| Self::ALL.get(n));
        mode.copied().unwrap_or_default()
    }

    pub fn number(self) -> i8 {
        self as i8
    }

    /// The one a sneaking click changes to.
    pub fn next(self) -> Self {
        Self::of((i64::from(self.number()) + 1) % Self::ALL.len() as i64)
    }

    pub fn cost(self) -> f32 {
        match self {
            Self::Panel | Self::HalfPanel => 0.5,
            Self::Stairs => 0.75,
            Self::Block | Self::InvertedPanel | Self::InvertedHalfPanel => 1.0,
            Self::InvertedStairs => 1.25,
            Self::InvertedBlock => 1.5,
        }
    }

    pub fn shape(self) -> Shape {
        match self {
            Self::Block | Self::InvertedBlock => Shape::Block,
            Self::Panel | Self::InvertedPanel => Shape::Panel,
            Self::HalfPanel | Self::InvertedHalfPanel => Shape::HalfPanel,
            Self::Stairs | Self::InvertedStairs => Shape::Stairs,
        }
    }

    pub fn is_inverted(self) -> bool {
        self.number() >= Self::InvertedBlock.number()
    }

    /// The end of its translation key.
    pub fn name(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Panel => "panel",
            Self::HalfPanel => "half_panel",
            Self::Stairs => "stairs",
            Self::InvertedBlock => "inverted_block",
            Self::InvertedPanel => "inverted_panel",
            Self::InvertedHalfPanel => "inverted_half_panel",
            Self::InvertedStairs => "inverted_stairs",
        }
    }
}

/// The uses in a saved `Uses`: none for a number that is none.
pub fn uses(saved: f32) -> f32 {
    if saved.is_finite() {
        saved.max(0.0)
    } else {
        0.0
    }
}

/// What a click on a block does with the item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// Used up: the item goes.
    Gone,
    /// Too little left for this mode.
    Nothing,
    Places,
}

pub fn click(uses: f32, mode: Mode) -> Click {
    if uses <= 0.0 {
        Click::Gone
    } else if uses < mode.cost() {
        Click::Nothing
    } else {
        Click::Places
    }
}

/// The uses a placement leaves; None when the item goes with the last of them.
pub fn placed(uses: f32, mode: Mode, creative: bool) -> Option<f32> {
    if creative {
        return Some(uses);
    }
    spent(uses, mode.cost())
}

/// What is left in the grid of a pencil or crayon that was crafted with (`getContainerItem`).
pub fn crafted(uses: f32) -> Option<f32> {
    spent(uses, 1.0)
}

fn spent(uses: f32, cost: f32) -> Option<f32> {
    let left = uses - cost;
    (left > 0.0).then_some(left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_of_modes() {
        let table = [
            (1.0, Shape::Block, false),
            (0.5, Shape::Panel, false),
            (0.5, Shape::HalfPanel, false),
            (0.75, Shape::Stairs, false),
            (1.5, Shape::Block, true),
            (1.0, Shape::Panel, true),
            (1.0, Shape::HalfPanel, true),
            (1.25, Shape::Stairs, true),
        ];
        for (number, (mode, row)) in Mode::ALL.into_iter().zip(table).enumerate() {
            assert_eq!(usize::from(mode.number() as u8), number);
            assert_eq!(Mode::of(number as i64), mode);
            assert_eq!((mode.cost(), mode.shape(), mode.is_inverted()), row);
        }
    }

    #[test]
    fn the_modes_go_round() {
        let mut mode = Mode::Block;
        for expected in 1..=8 {
            mode = mode.next();
            assert_eq!(mode.number(), expected % 8);
        }
    }

    #[test]
    fn ten_uses_place_so_many() {
        for (mode, times, left) in [
            (Mode::Block, 10, None),
            (Mode::Panel, 20, None),
            (Mode::HalfPanel, 20, None),
            (Mode::Stairs, 13, Some(0.25)),
            (Mode::InvertedBlock, 6, Some(1.0)),
            (Mode::InvertedPanel, 10, None),
            (Mode::InvertedHalfPanel, 10, None),
            (Mode::InvertedStairs, 8, None),
        ] {
            let mut uses = Some(10.0);
            let mut placements = 0;
            while let Some(now) = uses.filter(|&now| click(now, mode) == Click::Places) {
                uses = placed(now, mode, false);
                placements += 1;
            }
            assert_eq!((placements, uses), (times, left), "{mode:?}");
        }
    }

    #[test]
    fn creative_players_use_nothing_up() {
        assert_eq!(placed(1.0, Mode::Block, true), Some(1.0));
        assert_eq!(placed(1.0, Mode::Block, false), None);
    }

    #[test]
    fn an_empty_one_goes_and_a_short_one_stays() {
        assert_eq!(click(0.0, Mode::Panel), Click::Gone);
        assert_eq!(click(0.4, Mode::Panel), Click::Nothing);
        assert_eq!(click(0.5, Mode::Panel), Click::Places);
    }

    #[test]
    fn crafting_takes_one_use() {
        assert_eq!(crafted(10.0), Some(9.0));
        assert_eq!(crafted(1.0), None);
        assert_eq!(crafted(0.5), None);
    }

    #[test]
    fn bad_data_is_bounded() {
        for number in [-1, 8, 99, i64::MAX, i64::MIN] {
            assert_eq!(Mode::of(number), Mode::Block);
        }
        assert_eq!(uses(f32::NAN), 0.0);
        assert_eq!(uses(f32::INFINITY), 0.0);
        assert_eq!(uses(-3.0), 0.0);
        assert_eq!(uses(2.5), 2.5);
    }
}
