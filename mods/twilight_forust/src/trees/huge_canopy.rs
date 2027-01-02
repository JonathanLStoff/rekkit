use super::{add, offset, roll, root_line, Cell, Dice, Piece, Plan, Pos, Tree, View};

const TRUNK: u8 = 1;
const BRANCH: u8 = 13;
const LEAVES: u8 = 1;

pub fn generate(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let mut height = 35;
    if roll(dice, 3) == 0 {
        height += roll(dice, 9);
        if roll(dice, 8) == 0 {
            height += roll(dice, 9);
        }
    }
    let mut plan = Plan::new(view);
    for dy in -6..=-1 {
        for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let at = [x, dy, z];
            if plan.air_around(at) {
                plan.set(at, Piece::Log(BRANCH));
            } else {
                plan.set(at, Piece::Root);
            }
        }
    }
    for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        plan.draw([x, 0, z], [x, height, z], Piece::Log(TRUNK));
    }
    cluster(&mut plan, [0, height, 0]);
    let shared = dice.unit();
    let branches = 5 + roll(dice, 3);
    for b in 0..branches {
        let h = height - 23 + (f64::from(b) * 1.5) as i32;
        let end = plan.branch(
            [0, h, 0],
            17.0,
            0.3 * f64::from(b) + shared,
            0.25,
            Piece::Log(BRANCH),
        );
        cluster(&mut plan, end);
    }
    let shared_roots = dice.unit();
    let roots = 4 + roll(dice, 3);
    for b in 0..roots {
        let start = [0, -b - 2, 0];
        let end = add(start, offset(8.0, 0.278 * f64::from(b) + shared_roots, 0.8));
        root_line(&mut plan, start, end);
    }
    Some(plan.finish())
}

fn cluster(plan: &mut Plan<'_>, p: Pos) {
    for side in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
        let far = [side[0] * 4, 0, side[2] * 4];
        plan.draw(add(p, side), add(p, far), Piece::Log(BRANCH));
    }
    for [x, z] in [
        [5, 1],
        [5, -1],
        [-5, 1],
        [-5, -1],
        [1, 5],
        [-1, 5],
        [1, -5],
        [-1, -5],
    ] {
        plan.set(add(p, [x, 0, z]), Piece::Log(BRANCH));
    }
    for (a, b) in [
        ([1, 0, 0], [4, 0, 3]),
        ([-1, 0, 0], [-4, 0, -3]),
        ([0, 0, 1], [-3, 0, 4]),
        ([0, 0, -1], [3, 0, -4]),
    ] {
        plan.draw(add(p, a), add(p, b), Piece::Log(BRANCH));
    }
    for (dy, rad) in [(-2, 4), (-1, 7), (0, 8), (1, 6), (2, 3)] {
        plan.disc(add(p, [0, dy, 0]), rad, Piece::Leaves(LEAVES));
    }
}
