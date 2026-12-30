//! The arcane alembic (`TileAlembic`): what it holds, and where it may be placed (`BlockCrucibleItem`).

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;

pub const BLOCK: &str = "thaumrust_3:arcane_alembic";
pub const CRUCIBLE: &str = "thaumrust_3:crucible";
/// The most an alembic holds.
pub const CAPACITY: i32 = 16;

/// One aspect and its amount. An empty one takes any aspect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alembic {
    aspect: Aspect,
    amount: i32,
}

impl Default for Alembic {
    fn default() -> Self {
        Self::holding(Aspect::Unknown, 0)
    }
}

impl Alembic {
    /// One with this in it, as far as it fits.
    pub fn holding(aspect: Aspect, amount: i32) -> Self {
        Self {
            aspect,
            amount: amount.clamp(0, CAPACITY),
        }
    }

    /// Adds what fits and returns the rest: all of it when another aspect is inside.
    #[must_use = "the rest is still the caller's"]
    pub fn add(&mut self, aspect: Aspect, amount: i32) -> i32 {
        if amount <= 0 || (self.amount > 0 && aspect != self.aspect) {
            return amount;
        }
        let added = amount.min(CAPACITY - self.amount);
        self.aspect = aspect;
        self.amount += added;
        amount - added
    }

    /// Takes the whole amount, or nothing and answers false.
    #[must_use = "nothing was taken if this is false"]
    pub fn take(&mut self, aspect: Aspect, amount: i32) -> bool {
        let taken = amount >= 0 && self.has(aspect, amount);
        if taken {
            self.amount -= amount;
        }
        taken
    }

    pub fn has(&self, aspect: Aspect, amount: i32) -> bool {
        aspect == self.aspect && self.amount >= amount
    }

    /// How much of this aspect is inside.
    pub fn amount(&self, aspect: Aspect) -> i32 {
        if aspect == self.aspect {
            self.amount
        } else {
            0
        }
    }

    /// What is inside; none when empty.
    pub fn contents(&self) -> Option<(Aspect, i32)> {
        (self.amount > 0).then_some((self.aspect, self.amount))
    }

    /// The same as a list, empty when the alembic is.
    pub fn aspects(&self) -> AspectList {
        self.contents().into_iter().collect()
    }
}

/// The block a player clicks with an alembic in hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clicked {
    Crucible,
    /// One the alembic takes the place of, such as tall grass.
    Replaceable,
    Other,
}

/// Which way an alembic turns when placed: to the first crucible beside it, in the original's order.
/// None where it cannot be placed. `crucible_at` tells whether one stands on that side of the new block.
pub fn placement(
    clicked: Clicked,
    face: Direction,
    crucible_at: impl Fn(Direction) -> bool,
) -> Option<Direction> {
    let upright = matches!(face, Direction::Down | Direction::Up);
    if clicked == Clicked::Other || (clicked == Clicked::Crucible && upright) {
        return None;
    }
    [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ]
    .into_iter()
    .find(|&side| crucible_at(side))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::*;

    #[test]
    fn it_fills_to_16_and_returns_the_rest() {
        let mut alembic = Alembic::default();
        assert_eq!(alembic.add(Aspect::Power, 10), 0);
        assert_eq!(alembic.add(Aspect::Power, 10), 4);
        assert_eq!(alembic.amount(Aspect::Power), 16);
        assert_eq!(alembic.add(Aspect::Power, 3), 3);
        assert_eq!(Alembic::default().add(Aspect::Fire, 40), 24);
    }

    #[test]
    fn it_refuses_another_aspect_until_it_is_empty() {
        let mut alembic = Alembic::holding(Aspect::Fire, 5);
        assert_eq!(alembic.add(Aspect::Water, 7), 7);
        assert_eq!(alembic.contents(), Some((Aspect::Fire, 5)));
        assert!(alembic.take(Aspect::Fire, 5));
        assert_eq!(alembic.contents(), None);
        assert!(alembic.aspects().is_empty());
        assert_eq!(alembic.add(Aspect::Water, 7), 0);
        assert_eq!(alembic.contents(), Some((Aspect::Water, 7)));
        assert_eq!(alembic.aspects().amount(Aspect::Water), 7);
    }

    #[test]
    fn taking_is_all_or_nothing() {
        let mut alembic = Alembic::holding(Aspect::Fire, 15);
        assert!(alembic.take(Aspect::Fire, 8));
        assert!(!alembic.take(Aspect::Fire, 8));
        assert!(!alembic.take(Aspect::Water, 1));
        assert!(!alembic.take(Aspect::Fire, -1));
        assert_eq!(alembic.amount(Aspect::Fire), 7);
        assert_eq!(alembic.amount(Aspect::Water), 0);
        assert!(alembic.has(Aspect::Fire, 7) && !alembic.has(Aspect::Fire, 8));
    }

    #[test]
    fn a_reload_keeps_aspect_and_amount() {
        let alembic = Alembic::holding(Aspect::Power, 11);
        let saved = serde_json::to_string(&alembic).unwrap();
        assert_eq!(serde_json::from_str::<Alembic>(&saved).unwrap(), alembic);
        let full = Alembic::holding(Aspect::Power, 99);
        assert_eq!(full.amount(Aspect::Power), 16);
        assert_eq!(Alembic::holding(Aspect::Power, -1).contents(), None);
    }

    #[test]
    fn it_is_placed_beside_a_crucible_and_turns_to_it() {
        for side in [North, South, West, East] {
            let beside = |at| at == side;
            let face = side.opposite();
            assert_eq!(placement(Clicked::Crucible, face, beside), Some(side));
            assert_eq!(placement(Clicked::Replaceable, Up, beside), Some(side));
            assert_eq!(placement(Clicked::Other, face, beside), None);
        }
        // Between two, the original's order decides, not the click.
        let two = |at| matches!(at, North | East);
        assert_eq!(placement(Clicked::Crucible, West, two), Some(North));
    }

    #[test]
    fn it_is_not_placed_on_top_or_bottom_nor_without_a_crucible() {
        for face in [Up, Down] {
            assert_eq!(placement(Clicked::Crucible, face, |_| true), None);
        }
        assert_eq!(placement(Clicked::Replaceable, Up, |_| false), None);
    }
}
