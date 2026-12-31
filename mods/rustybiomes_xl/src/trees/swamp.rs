use super::{Axis, Cell, Dice, Face, Piece, Plan, Pos, View};

const VINE_DROP: i32 = 4;
const SIDES: [(i32, i32, Face); 4] = [
    (-1, 0, Face::East),
    (1, 0, Face::West),
    (0, -1, Face::South),
    (0, 1, Face::North),
];

pub fn grow(view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    let start = sink(view, base);
    let height = 10 + dice.below(4) as i32;
    if view.cell(shift(start, [0, -1, 0])) != Cell::Soil || !room_clear(view, start, height) {
        return None;
    }
    let mut plan = Plan::default();
    plan.put(shift(start, [0, -1, 0]), Piece::Soil);
    for (at, corner) in crown_cells(start, height) {
        if !corner || dice.below(2) == 0 {
            leaf(view, &mut plan, at);
        }
    }
    for k in 0..height {
        plan.put(shift(start, [0, k, 0]), Piece::Log(Axis::Y));
    }
    for (cell, _) in crown_cells(start, height) {
        for (dx, dz, face) in SIDES {
            let beside = shift(cell, [dx, 0, dz]);
            if view.cell(beside) == Cell::Air && !plan.holds(beside) && dice.below(4) == 0 {
                hang(view, &mut plan, beside, face);
            }
        }
    }
    Some(plan)
}

fn sink(view: &dyn View, base: Pos) -> Pos {
    let mut at = base;
    while view.cell(shift(at, [0, -1, 0])) == Cell::Water {
        at = shift(at, [0, -1, 0]);
    }
    at
}

fn room_clear(view: &dyn View, base: Pos, height: i32) -> bool {
    (0..height + 2).all(|k| {
        let r = match k {
            0 => 0,
            k if k >= height => 3,
            _ => 1,
        };
        (-r..=r).all(|dx| (-r..=r).all(|dz| clearable(view.cell(shift(base, [dx, k, dz])), k == 0)))
    })
}

fn clearable(cell: Cell, base_layer: bool) -> bool {
    matches!(
        cell,
        Cell::Air | Cell::Leaves | Cell::Plant | Cell::Log | Cell::Soil
    ) || (base_layer && cell == Cell::Water)
}

fn crown_cells(base: Pos, height: i32) -> Vec<(Pos, bool)> {
    let mut cells = Vec::new();
    for d in -3i32..=0 {
        let r = 2 - d / 2;
        for dx in -r..=r {
            for dz in -r..=r {
                let corner = dx.abs() == r && dz.abs() == r;
                if corner && d == 0 {
                    continue;
                }
                cells.push((shift(base, [dx, height + d, dz]), corner));
            }
        }
    }
    cells
}

fn hang(view: &dyn View, plan: &mut Plan, top: Pos, face: Face) {
    for k in 0..=VINE_DROP {
        let at = shift(top, [0, -k, 0]);
        if view.cell(at) != Cell::Air || plan.holds(at) {
            break;
        }
        plan.put(at, Piece::Vine(face));
    }
}

fn shift(p: Pos, d: [i32; 3]) -> Pos {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

fn leaf(view: &dyn View, plan: &mut Plan, at: Pos) {
    if matches!(view.cell(at), Cell::Air | Cell::Plant) && !plan.holds(at) {
        plan.put(at, Piece::Leaves);
    }
}
