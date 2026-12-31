use std::f64::consts::TAU;

use super::{Axis, Cell, Dice, Piece, Plan, Pos, View};

const BIG_MIN_OPEN: i32 = 6;

pub fn small(view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    let height = 4 + dice.below(3) as i32;
    if !fits(view, base, height) {
        return None;
    }
    let mut plan = Plan::default();
    plan.put(shift(base, [0, -1, 0]), Piece::Soil);
    for k in 0..height {
        plan.put(shift(base, [0, k, 0]), Piece::Log(Axis::Y));
    }
    for (at, corner) in canopy_cells(base, height) {
        if !corner || dice.below(2) == 0 {
            leaf(view, &mut plan, at);
        }
    }
    Some(plan)
}

pub fn big(view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    if view.cell(shift(base, [0, -1, 0])) != Cell::Soil {
        return None;
    }
    let limit = trunk_limit(view, base, 5 + dice.below(12) as i32)?;
    let trunk = ((f64::from(limit) * 0.618) as i32).min(limit - 1);
    let nodes = crown_nodes(view, dice, base, limit, trunk);
    let mut plan = Plan::default();
    plan.put(shift(base, [0, -1, 0]), Piece::Soil);
    for k in 0..=trunk {
        plan.put(shift(base, [0, k, 0]), Piece::Log(Axis::Y));
    }
    for &node in &nodes {
        if 5 * (node[1] - base[1]) >= limit {
            branch(&mut plan, base, node);
        }
    }
    for &node in &nodes {
        leaf_column(view, &mut plan, node);
    }
    Some(plan)
}

fn fits(view: &dyn View, base: Pos, height: i32) -> bool {
    view.cell(shift(base, [0, -1, 0])) == Cell::Soil && room_clear(view, base, height)
}

fn room_clear(view: &dyn View, base: Pos, height: i32) -> bool {
    (0..height + 2).all(|k| {
        let r = match k {
            0 => 0,
            k if k >= height => 2,
            _ => 1,
        };
        (-r..=r).all(|dx| (-r..=r).all(|dz| clearable(view.cell(shift(base, [dx, k, dz])))))
    })
}

fn clearable(cell: Cell) -> bool {
    matches!(
        cell,
        Cell::Air | Cell::Leaves | Cell::Plant | Cell::Log | Cell::Soil
    )
}

fn open(cell: Cell) -> bool {
    matches!(cell, Cell::Air | Cell::Leaves | Cell::Plant)
}

fn canopy_cells(base: Pos, height: i32) -> Vec<(Pos, bool)> {
    let mut cells = Vec::new();
    for d in -3i32..=0 {
        let r = 1 - d / 2;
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

fn trunk_limit(view: &dyn View, base: Pos, limit: i32) -> Option<i32> {
    match (0..limit).find(|&k| !open(view.cell(shift(base, [0, k, 0])))) {
        None => Some(limit),
        Some(k) if k < BIG_MIN_OPEN => None,
        Some(k) => Some(k),
    }
}

fn crown_nodes(
    view: &dyn View,
    dice: &mut dyn Dice,
    base: Pos,
    limit: i32,
    trunk: i32,
) -> Vec<Pos> {
    let count = (1.382 + (f64::from(limit) / 13.0).powi(2)) as u32;
    let mut nodes = Vec::new();
    for d in 0..=limit - 4 {
        let Some(width) = crown_width(d, limit) else {
            continue;
        };
        for _ in 0..count {
            let angle = dice.unit() * TAU;
            let radius = width * (dice.unit() + 0.328);
            let node = [
                base[0] + (angle.cos() * radius).round() as i32,
                base[1] + d,
                base[2] + (angle.sin() * radius).round() as i32,
            ];
            if sight(view, base, trunk, node) {
                nodes.push(node);
            }
        }
    }
    nodes
}

fn crown_width(d: i32, limit: i32) -> Option<f64> {
    let (d, limit) = (f64::from(d), f64::from(limit));
    if d < 0.3 * limit {
        return None;
    }
    let centre = limit / 2.0;
    let t = (d - centre) / centre;
    Some(centre * (1.0 - t * t).max(0.0).sqrt())
}

fn sight(view: &dyn View, base: Pos, trunk: i32, node: Pos) -> bool {
    let horizontal = f64::from(node[0] - base[0]).hypot(f64::from(node[2] - base[2]));
    let drop = (0.381 * horizontal) as i32;
    let high = (node[1] - drop).min(base[1] + trunk);
    let level = [base[0], node[1], base[2]];
    let slope = [base[0], high, base[2]];
    clear(view, &line(level, node)) && clear(view, &line(slope, node))
}

fn clear(view: &dyn View, cells: &[Pos]) -> bool {
    cells.iter().all(|&at| open(view.cell(at)))
}

fn branch(plan: &mut Plan, base: Pos, node: Pos) {
    let axis = if (node[0] - base[0]).abs() >= (node[2] - base[2]).abs() {
        Axis::X
    } else {
        Axis::Z
    };
    for at in line([base[0], node[1], base[2]], node) {
        plan.put(at, Piece::Log(axis));
    }
}

fn leaf_column(view: &dyn View, plan: &mut Plan, node: Pos) {
    for layer in 0..4 {
        let r = if layer == 0 || layer == 3 { 2 } else { 3 };
        for dx in -r..=r {
            for dz in -r..=r {
                if dx * dx + dz * dz <= r * r + r {
                    leaf(view, plan, shift(node, [dx, layer, dz]));
                }
            }
        }
    }
}

fn line(from: Pos, to: Pos) -> Vec<Pos> {
    let steps = (0..3).map(|i| (to[i] - from[i]).abs()).fold(0, i32::max);
    (1..=steps)
        .map(|s| std::array::from_fn(|i| from[i] + (to[i] - from[i]) * s / steps))
        .collect()
}

fn shift(p: Pos, d: [i32; 3]) -> Pos {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

fn leaf(view: &dyn View, plan: &mut Plan, at: Pos) {
    if matches!(view.cell(at), Cell::Air | Cell::Plant) && !plan.holds(at) {
        plan.put(at, Piece::Leaves);
    }
}
