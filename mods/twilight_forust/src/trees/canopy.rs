use super::{add, offset, roll, root_line, Cell, Dice, Piece, Plan, Pos, Tree, View};

const TRUNK: u8 = 1;
const BRANCH: u8 = 13;
const LEAVES: u8 = 1;

pub fn generate(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    let mut height = 20;
    if roll(dice, 3) == 0 {
        height += roll(dice, 5);
    }
    if roll(dice, 8) == 0 {
        height += roll(dice, 5);
    }
    fixed(view, dice, height)
}

pub fn fixed(view: &dyn View, dice: &mut dyn Dice, height: i32) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let mut plan = Plan::new(view);
    plan.draw([0, 0, 0], [0, height, 0], Piece::Log(TRUNK));
    crown(&mut plan, [0, height, 0]);
    let shared = dice.unit();
    let branches = 3 + roll(dice, 2);
    for i in 1..branches {
        let start = [0, height - 10 + i, 0];
        let end = plan.branch(
            start,
            9.0,
            0.3 * f64::from(i) + shared,
            0.2,
            Piece::Log(BRANCH),
        );
        crown(&mut plan, end);
    }
    let base = [0, -1, 0];
    let under = if plan.air_around(base) {
        Piece::Log(0)
    } else {
        Piece::Root
    };
    plan.set(base, under);
    let shared_roots = dice.unit();
    let roots = 3 + roll(dice, 2);
    for b in 0..roots {
        let start = [0, -b - 2, 0];
        let end = add(start, offset(6.0, 0.3 * f64::from(b) + shared_roots, 0.8));
        root_line(&mut plan, start, end);
    }
    Some(plan.finish())
}

fn crown(plan: &mut Plan<'_>, top: Pos) {
    for side in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
        plan.set(add(top, side), Piece::Log(BRANCH));
    }
    plan.disc(add(top, [0, -1, 0]), 3, Piece::Leaves(LEAVES));
    plan.disc(top, 4, Piece::Leaves(LEAVES));
    plan.disc(add(top, [0, 1, 0]), 2, Piece::Leaves(LEAVES));
}
