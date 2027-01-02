use super::{add, offset, roll, root_walk, Cell, Dice, Piece, Plan, Pos, Tree, View};

const TRUNK: u8 = 2;
const BRANCH: u8 = 14;
const LEAVES: u8 = 2;

pub fn generate(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let mut plan = Plan::new(view);
    let top = 5 + 6 + roll(dice, 3);
    plan.draw([0, 5, 0], [0, top, 0], Piece::Log(TRUNK));
    cluster(&mut plan, dice, [0, top, 0]);
    let shared = dice.unit();
    let branches = roll(dice, 3);
    for i in 0..branches {
        let len = 6.0 + f64::from(roll(dice, 2));
        let angle = 0.3 * f64::from(i) + shared;
        let end = plan.branch([0, 7 + i, 0], len, angle, 0.25, Piece::Log(BRANCH));
        cluster(&mut plan, dice, end);
    }
    let shared_roots = dice.unit();
    let roots = 3 + roll(dice, 2);
    for i in 0..roots {
        let tilt = 0.75 + 0.1 * dice.unit();
        let start = [0, 5, 0];
        let end = add(start, offset(12.0, 0.4 * f64::from(i) + shared_roots, tilt));
        root_walk(&mut plan, start, end, BRANCH);
    }
    Some(plan.finish())
}

fn cluster(plan: &mut Plan<'_>, dice: &mut dyn Dice, c: Pos) {
    let size = 2 + roll(dice, 3);
    if size > 2 {
        for side in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
            plan.set(add(c, side), Piece::Log(BRANCH));
        }
    }
    plan.disc(add(c, [0, -1, 0]), size - 1, Piece::Leaves(LEAVES));
    plan.disc(c, size, Piece::Leaves(LEAVES));
    plan.disc(add(c, [0, 1, 0]), size - 2, Piece::Leaves(LEAVES));
}
