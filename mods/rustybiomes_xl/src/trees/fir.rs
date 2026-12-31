use super::{Axis, Cell, Corner, Dice, Piece, Plan, Pos, View};

const QUAD: [(i32, i32, Corner); 4] = [
    (0, 0, Corner::NorthWest),
    (1, 0, Corner::NorthEast),
    (0, 1, Corner::SouthWest),
    (1, 1, Corner::SouthEast),
];

#[derive(Clone, Copy)]
pub(super) struct Spar {
    pub height: i32,
    pub bare: i32,
    pub widest: i32,
}

pub(super) fn roll(dice: &mut dyn Dice, bound: u32) -> i32 {
    dice.below(bound) as i32
}

pub(super) fn at(base: Pos, [dx, dy, dz]: Pos) -> Pos {
    [base[0] + dx, base[1] + dy, base[2] + dz]
}

pub(super) fn grounded(view: &dyn View, base: Pos, footprint: &[(i32, i32)]) -> bool {
    footprint
        .iter()
        .all(|&(dx, dz)| view.cell(at(base, [dx, -1, dz])) == Cell::Soil)
}

pub(super) fn soil_under(plan: &mut Plan, base: Pos, footprint: &[(i32, i32)]) {
    for &(dx, dz) in footprint {
        plan.put(at(base, [dx, -1, dz]), Piece::Soil);
    }
}

pub(super) fn leaf_slot(cell: Cell) -> bool {
    matches!(cell, Cell::Air | Cell::Plant)
}

pub(super) fn log_slot(cell: Cell) -> bool {
    matches!(cell, Cell::Air | Cell::Leaves)
}

pub(super) fn put_if(
    view: &dyn View,
    plan: &mut Plan,
    pos: Pos,
    piece: Piece,
    slot: fn(Cell) -> bool,
) {
    if slot(view.cell(pos)) {
        plan.put(pos, piece);
    }
}

pub(super) fn span(lo: i32, hi: i32) -> impl Iterator<Item = (i32, i32)> {
    (lo..=hi).flat_map(move |dx| (lo..=hi).map(move |dz| (dx, dz)))
}

pub(super) fn square(radius: i32) -> impl Iterator<Item = (i32, i32)> {
    span(-radius, radius)
}

pub(super) fn ring(radius: i32) -> impl Iterator<Item = (i32, i32)> {
    square(radius).filter(move |&(dx, dz)| radius == 0 || dx.abs() != radius || dz.abs() != radius)
}

pub(super) fn spire(dice: &mut dyn Dice, layers: i32, widest: i32) -> Vec<i32> {
    let mut radius = roll(dice, 2);
    let mut cap = 1;
    let mut reset = roll(dice, 2);
    let mut radii = Vec::new();
    for _ in 0..layers {
        radii.push(radius);
        if radius >= cap {
            radius = reset;
            reset = 1;
            cap = (cap + 1).min(widest);
        } else {
            radius += 1;
        }
    }
    radii
}

pub fn small(view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    let shape = Spar {
        height: 24 + roll(dice, 8),
        bare: 1 + roll(dice, 12),
        widest: 2 + roll(dice, 6),
    };
    let footprint = [(0, 0)];
    if !grounded(view, base, &footprint) || !fir_room(view, base, shape) {
        return None;
    }
    let mut plan = Plan::default();
    soil_under(&mut plan, base, &footprint);
    for (i, radius) in spire(dice, shape.bare + 1, shape.widest)
        .into_iter()
        .enumerate()
    {
        let dy = shape.height - i as i32;
        for (dx, dz) in ring(radius) {
            put_if(
                view,
                &mut plan,
                at(base, [dx, dy, dz]),
                Piece::Leaves,
                leaf_slot,
            );
        }
    }
    for dy in 0..shape.height - roll(dice, 3) {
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

fn fir_room(view: &dyn View, base: Pos, shape: Spar) -> bool {
    (0..=shape.height + 1).all(|dy| {
        let radius = if dy >= shape.height - shape.bare {
            shape.widest
        } else {
            0
        };
        square(radius)
            .all(|(dx, dz)| matches!(view.cell(at(base, [dx, dy, dz])), Cell::Air | Cell::Leaves))
    })
}

pub fn huge(view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    let shape = Spar {
        height: 32 + roll(dice, 16),
        bare: 1 + roll(dice, 12),
        widest: 2 + roll(dice, 9),
    };
    quad_tree(view, dice, base, shape, |cell| {
        matches!(cell, Cell::Air | Cell::Leaves)
    })
}

pub(super) fn quad_tree(
    view: &dyn View,
    dice: &mut dyn Dice,
    base: Pos,
    shape: Spar,
    free: fn(Cell) -> bool,
) -> Option<Plan> {
    let footprint = QUAD.map(|(dx, dz, _)| (dx, dz));
    if !grounded(view, base, &footprint) || !quad_room(view, base, shape, free) {
        return None;
    }
    let mut plan = Plan::default();
    soil_under(&mut plan, base, &footprint);
    let layers = shape.height - shape.bare + 1;
    for (i, radius) in spire(dice, layers, shape.widest).into_iter().enumerate() {
        quad_crown(view, &mut plan, base, shape.height - i as i32, radius);
    }
    for dy in 0..shape.height - roll(dice, 3) {
        quad_trunk(view, &mut plan, base, dy);
    }
    Some(plan)
}

fn quad_room(view: &dyn View, base: Pos, shape: Spar, free: fn(Cell) -> bool) -> bool {
    (0..=shape.height + 1).all(|dy| {
        let clear = |(dx, dz): (i32, i32)| free(view.cell(at(base, [dx, dy, dz])));
        if dy < shape.bare {
            QUAD.iter().all(|&(dx, dz, _)| clear((dx, dz)))
        } else {
            span(-shape.widest, shape.widest + 1).all(clear)
        }
    })
}

fn quad_crown(view: &dyn View, plan: &mut Plan, base: Pos, dy: i32, radius: i32) {
    for (cx, cz) in ring(radius) {
        for (ox, oz, _) in QUAD {
            put_if(
                view,
                plan,
                at(base, [cx + ox, dy, cz + oz]),
                Piece::Leaves,
                leaf_slot,
            );
        }
    }
}

fn quad_trunk(view: &dyn View, plan: &mut Plan, base: Pos, dy: i32) {
    for (ox, oz, corner) in QUAD {
        put_if(
            view,
            plan,
            at(base, [ox, dy, oz]),
            Piece::Quarter(corner, Axis::Y),
            log_slot,
        );
    }
}
