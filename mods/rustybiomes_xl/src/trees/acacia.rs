use super::fir::{at, grounded, leaf_slot, log_slot, put_if, roll, soil_under, square};
use super::{Axis, Cell, Dice, Piece, Plan, Pos, View};

const FOOTPRINT: [(i32, i32); 1] = [(0, 0)];

pub fn grow(view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    let height = 6 + roll(dice, 4);
    if !grounded(view, base, &FOOTPRINT) || !room(view, base, height) {
        return None;
    }
    let mut plan = Plan::default();
    soil_under(&mut plan, base, &FOOTPRINT);
    canopy(view, dice, &mut plan, base, height);
    for dy in 0..height {
        put_if(
            view,
            &mut plan,
            at(base, [0, dy, 0]),
            Piece::Log(Axis::Y),
            log_slot,
        );
    }
    Some(plan)
}

fn room(view: &dyn View, base: Pos, height: i32) -> bool {
    (0..=height + 1).all(|dy| {
        let radius = match dy {
            0 => 0,
            d if d >= height => 2,
            _ => 1,
        };
        square(radius).all(|(dx, dz)| {
            !matches!(
                view.cell(at(base, [dx, dy, dz])),
                Cell::Solid | Cell::Outside
            )
        })
    })
}

fn canopy(view: &dyn View, dice: &mut dyn Dice, plan: &mut Plan, base: Pos, height: i32) {
    for layer in 0..4 {
        let radius = 4 - layer;
        let dy = height - 3 + layer;
        let top = layer == 3;
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                let corner = dx.abs() == radius && dz.abs() == radius;
                if corner && (top || dice.below(2) == 0) {
                    continue;
                }
                put_if(view, plan, at(base, [dx, dy, dz]), Piece::Leaves, leaf_slot);
            }
        }
    }
}
