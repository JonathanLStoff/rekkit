use crate::trees::{Cell, Dice, Pos, View};

const SPIKE: &str = "minecraft:stone";
const SCAN: i32 = 64;
const MAX_LENGTH: i32 = 16;

pub fn plan(view: &dyn View, dice: &mut dyn Dice) -> Option<Vec<(Pos, &'static str)>> {
    let ceiling = (0..=SCAN).find(|&k| view.cell([0, k, 0]) != Cell::Air)?;
    if view.cell([0, ceiling, 0]) != Cell::Solid {
        return None;
    }
    let floor = (0..=SCAN)
        .map(|k| -k)
        .find(|&k| view.cell([0, k, 0]) != Cell::Air)
        .unwrap_or(-SCAN);
    let length = (ceiling - floor).min(MAX_LENGTH);
    let mut out = Vec::new();
    let diameter = (f64::from(length) / 4.5) as i32;
    for dx in -diameter..=diameter {
        for dz in -diameter..=diameter {
            let (a, b) = (dx.abs(), dz.abs());
            let dist = (f64::from(a.max(b)) + f64::from(a.min(b)) * 0.5) as i32;
            let spike = if dist == 0 {
                length
            } else {
                dice.below((f64::from(length) / (f64::from(dist) + 0.25)) as u32) as i32
            };
            if view.cell([dx, ceiling + 1, dz]) != Cell::Solid {
                continue;
            }
            for k in 0..spike {
                let at = [dx, ceiling - k, dz];
                if view.cell(at) == Cell::Air {
                    out.push((at, SPIKE));
                }
            }
        }
    }
    Some(out)
}
