use super::fir::{quad_tree, roll, Spar};
use super::{Cell, Dice, Plan, Pos, View};

pub fn grow(view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    let shape = Spar {
        height: 32 + roll(dice, 30),
        bare: 1 + roll(dice, 12),
        widest: 2 + roll(dice, 6),
    };
    quad_tree(view, dice, base, shape, |cell| {
        !matches!(cell, Cell::Leaves | Cell::Outside)
    })
}
