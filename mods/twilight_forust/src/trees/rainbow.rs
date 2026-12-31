use super::{add, line, roll, Cell, Dice, Piece, Plan, Pos, Tree, View};
use std::f64::consts::TAU;

const LOG: u8 = 0;
const LEAVES: u8 = 3;
const LEAF_DIST: i32 = 4;

pub fn large(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let mut limit = 5 + roll(dice, 12);
    for k in 0..limit {
        if !matches!(view.cell([0, k, 0]), Cell::Air | Cell::Plant) {
            if k < 6 {
                return None;
            }
            limit = k;
            break;
        }
    }
    let attach_top = ((f64::from(limit) * 0.618) as i32).min(limit - 1);
    let var1 = ((1.382 + (f64::from(limit) / 13.0).powi(2)) as i32).max(1);
    let mut nodes: Vec<(Pos, i32)> = vec![([0, limit - LEAF_DIST, 0], attach_top)];
    for level in (0..=limit - LEAF_DIST).rev() {
        let env = envelope(limit, level);
        if env < 0.0 {
            continue;
        }
        for _ in 0..var1 {
            let radius = env * (dice.unit() + 0.328);
            let angle = dice.unit() * TAU;
            let x = (radius * angle.sin() + 0.5).floor() as i32;
            let z = (radius * angle.cos() + 0.5).floor() as i32;
            let node = [x, level, z];
            let clear_up = (0..LEAF_DIST)
                .all(|k| matches!(view.cell(add(node, [0, k, 0])), Cell::Air | Cell::Plant));
            if !clear_up {
                continue;
            }
            let dist = f64::from(x * x + z * z).sqrt();
            let attach = ((f64::from(level) - dist * 0.381) as i32).min(attach_top);
            let stem_clear = line([0, attach, 0], node)
                .into_iter()
                .all(|p| matches!(view.cell(p), Cell::Air | Cell::Plant));
            if stem_clear {
                nodes.push((node, attach));
            }
        }
    }
    let mut plan = Plan::new(view);
    for &(node, _) in &nodes {
        for k in 0..LEAF_DIST {
            let r = if k == 0 || k == LEAF_DIST - 1 {
                2.0
            } else {
                3.0
            };
            let reach = (r + 0.618) as i32;
            for dx in -reach..=reach {
                for dz in -reach..=reach {
                    let edge =
                        (f64::from(dx.abs()) + 0.5).powi(2) + (f64::from(dz.abs()) + 0.5).powi(2);
                    if edge <= r * r {
                        plan.leaf(add(node, [dx, k, dz]), Piece::Leaves(LEAVES));
                    }
                }
            }
        }
    }
    axis_draw(&mut plan, [0, 0, 0], [0, attach_top, 0]);
    for &(node, attach) in &nodes {
        if f64::from(attach) >= 0.2 * f64::from(limit) {
            axis_draw(&mut plan, [0, attach, 0], node);
        }
    }
    Some(plan.finish())
}

fn envelope(limit: i32, level: i32) -> f64 {
    let limit = f64::from(limit);
    let t = f64::from(level);
    if t < 0.3 * limit {
        return -1.0;
    }
    let half = limit / 2.0;
    let d = half - t;
    if d.abs() >= half {
        0.0
    } else {
        (half * half - d * d).sqrt() * 0.5
    }
}

fn axis_draw(plan: &mut Plan<'_>, a: Pos, b: Pos) {
    for p in line(a, b) {
        let ox = (p[0] - a[0]).abs();
        let oz = (p[2] - a[2]).abs();
        let meta = if ox == 0 && oz == 0 {
            0
        } else if ox >= oz {
            4
        } else {
            8
        };
        plan.set(p, Piece::Log(LOG + meta));
    }
}
