use super::{add, canopy, offset, roll, root_line, Cell, Dice, Piece, Plan, Pos, Tree, View};

const TRANSFORMATION_HEIGHT: i32 = 11;
const TRANSFORMATION_CORE: u8 = 1;
const SORTING_LOG: u8 = 3;
const SORTING_LEAVES: u8 = 3;
const MINER_LOG: u8 = 14;
const MINER_BASE: u8 = 2;
const MINER_LEAVES: u8 = 2;
const MINER_ROOT_LENGTH: f64 = 6.0;
const MINER_ROOT_TILT: f64 = 0.8;

pub fn sorting(view: &dyn View) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let mut plan = Plan::new(view);
    for y in 0..=3 {
        plan.set([0, y, 0], Piece::Log(SORTING_LOG));
    }
    for centre in [2, 3] {
        plain_cube(&mut plan, [0, centre, 0], Piece::Leaves(SORTING_LEAVES));
    }
    plan.set([0, 1, 0], Piece::Core(SORTING_LOG));
    Some(plan.finish())
}

pub fn transformation(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    let mut tree = canopy::fixed(view, dice, TRANSFORMATION_HEIGHT)?;
    for (at, piece) in tree.iter_mut() {
        if *at == [0, 1, 0] {
            *piece = Piece::Core(TRANSFORMATION_CORE);
        }
    }
    Some(tree)
}

pub fn miner(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let mut plan = Plan::new(view);
    for y in 0..=9 {
        plan.set([0, y, 0], Piece::Log(MINER_LOG));
    }
    let mut branches = Vec::new();
    for side in [1, -1] {
        for (distance, height, bushy) in [
            (1, 9, true),
            (2, 9, false),
            (3, 8, false),
            (4, 7, false),
            (5, 6, false),
        ] {
            branches.push(([0, height, side * distance], bushy));
        }
    }
    for (cell, _) in &branches {
        plan.set(*cell, Piece::Log(MINER_LOG));
    }
    for (cell, bushy) in &branches {
        if *bushy {
            cube(&mut plan, *cell, Piece::Leaves(MINER_LEAVES));
        } else {
            plain_branch(&mut plan, *cell, Piece::Leaves(MINER_LEAVES));
        }
    }
    plan.set([0, 1, 0], Piece::Core(MINER_LOG));
    if plan.air_around([0, -1, 0]) {
        plan.set([0, -1, 0], Piece::Log(MINER_BASE));
    } else {
        plan.set([0, -1, 0], Piece::Root);
    }
    let roots = 3 + roll(dice, 2);
    let shared = dice.unit();
    for b in 0..roots {
        let start = [0, -b - 2, 0];
        let end = add(
            start,
            offset(
                MINER_ROOT_LENGTH,
                0.3 * f64::from(b) + shared,
                MINER_ROOT_TILT,
            ),
        );
        root_line(&mut plan, start, end);
    }
    Some(plan.finish())
}

fn cube(plan: &mut Plan<'_>, c: Pos, piece: Piece) {
    for dx in -1i32..=1 {
        for dy in -1i32..=1 {
            for dz in -1i32..=1 {
                plan.leaf(add(c, [dx, dy, dz]), piece);
            }
        }
    }
}

fn plain_branch(plan: &mut Plan<'_>, c: Pos, piece: Piece) {
    for dx in -1i32..=1 {
        for dy in -1i32..=1 {
            for dz in -1i32..=1 {
                if dy == 0 || dx == 0 {
                    plan.leaf(add(c, [dx, dy, dz]), piece);
                }
            }
        }
    }
}

fn plain_cube(plan: &mut Plan<'_>, c: Pos, piece: Piece) {
    for dx in -1i32..=1 {
        for dy in -1i32..=1 {
            for dz in -1i32..=1 {
                if dy == 0 || dx.abs() + dz.abs() <= 1 {
                    plan.leaf(add(c, [dx, dy, dz]), piece);
                }
            }
        }
    }
}
