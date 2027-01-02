use crate::trees::{Cell, Dice, Pos, View};
use std::f64::consts::PI;

const ROOT: &str = "twilight_forust:roots";

type Out = Vec<(Pos, &'static str)>;

fn roll(dice: &mut dyn Dice) -> f64 {
    f64::from(dice.below(1_000_000)) / 1_000_000.0
}

fn translate(from: [f64; 3], length: f64, angle: f64, tilt: f64) -> [f64; 3] {
    let theta = angle * 2.0 * PI;
    let phi = tilt * PI;
    [
        from[0] + length * phi.sin() * theta.cos(),
        from[1] + length * phi.cos(),
        from[2] + length * phi.sin() * theta.sin(),
    ]
}

fn to_pos(p: [f64; 3]) -> Pos {
    [p[0] as i32, p[1] as i32, p[2] as i32]
}

fn line(out: &mut Out, from: Pos, to: Pos) {
    let steps = (0..3).map(|i| (to[i] - from[i]).abs()).max().unwrap_or(0);
    for step in 0..=steps {
        let t = f64::from(step) / f64::from(steps.max(1));
        let at: Pos = std::array::from_fn(|i| {
            (f64::from(from[i]) + f64::from(to[i] - from[i]) * t).round() as i32
        });
        out.push((at, ROOT));
    }
}

fn draw_root(
    view: &dyn View,
    dice: &mut dyn Dice,
    out: &mut Out,
    origin: [f64; 3],
    length: f64,
    angle: f64,
    tilt: f64,
) -> bool {
    let dest = to_pos(translate(origin, length, angle, tilt));
    if view.cell(dest) != Cell::Solid {
        return false;
    }
    line(out, to_pos(origin), dest);
    let half = translate(origin, length / 2.0, angle, tilt);
    if length > 8.0 && dice.below(3) > 0 {
        let next_angle = (angle + 0.25 + roll(dice) * 0.5).rem_euclid(1.0);
        let next_tilt = 0.6 + roll(dice) * 0.3;
        draw_root(view, dice, out, half, length / 2.0, next_angle, next_tilt);
    }
    if length > 6.0 && dice.below(4) == 0 {
        let far = translate(half, 1.5, (angle + 0.5).rem_euclid(1.0), 0.75);
        let (a, b) = (to_pos(half), to_pos(far));
        for x in [a[0].min(b[0]), a[0].max(b[0])] {
            for y in [a[1].min(b[1]), a[1].max(b[1])] {
                for z in [a[2].min(b[2]), a[2].max(b[2])] {
                    out.push(([x, y, z], ROOT));
                }
            }
        }
    }
    true
}

pub fn plan(view: &dyn View, dice: &mut dyn Dice, height: i32) -> Option<Out> {
    if view.cell([0, 0, 0]) != Cell::Solid {
        return None;
    }
    let length = (roll(dice) * 6.0 + roll(dice) * 6.0 + 4.0).min(f64::from(height));
    let tilt = 0.6 + roll(dice) * 0.3;
    let angle = roll(dice);
    let mut out = Vec::new();
    draw_root(view, dice, &mut out, [0.0; 3], length, angle, tilt).then_some(out)
}
