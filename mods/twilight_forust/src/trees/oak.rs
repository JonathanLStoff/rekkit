use super::{roll, Cell, Dice, Piece, Plan, Tree, View};

const TRUNK: u8 = 0;

pub fn small(view: &dyn View, dice: &mut dyn Dice, min_height: i32, leaf_meta: u8) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let height = min_height + roll(dice, 2);
    for dy in 0..=height + 1 {
        let r = if dy == 0 {
            0
        } else if dy >= height - 1 {
            2
        } else {
            1
        };
        for dx in -r..=r {
            for dz in -r..=r {
                if !matches!(
                    view.cell([dx, dy, dz]),
                    Cell::Air | Cell::Leaves | Cell::Log | Cell::Soil
                ) {
                    return None;
                }
            }
        }
    }
    let mut plan = Plan::new(view);
    for y in (height - 3)..=height {
        let half = 3 - (height - y) / 2;
        for dx in -half..=half {
            for dz in -half..=half {
                let corner = dx.abs() == half && dz.abs() == half;
                if !corner || roll(dice, 2) == 0 {
                    plan.leaf([dx, y, dz], Piece::Leaves(leaf_meta));
                }
            }
        }
    }
    for y in 0..height {
        plan.set([0, y, 0], Piece::Log(TRUNK));
    }
    Some(plan.finish())
}
