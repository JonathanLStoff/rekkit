use crate::trees::{Cell, Dice, Pos, View};

pub fn plan(view: &dyn View, dice: &mut dyn Dice) -> Option<Vec<(Pos, &'static str)>> {
    let length = dice.below(10) as i32 + 5;
    if !(0..length).all(|k| matches!(view.cell([0, k, 0]), Cell::Air | Cell::Plant)) {
        return None;
    }
    if view.cell([0, -2, 0]) != Cell::Soil {
        return None;
    }
    let diameter = (f64::from(length) / 4.5) as i32;
    let mut out = Vec::new();
    for dx in -diameter..=diameter {
        for dz in -diameter..=diameter {
            let (a, b) = (dx.abs(), dz.abs());
            let dist = (f64::from(a.max(b)) + f64::from(a.min(b)) * 0.5) as i32;
            let mut spike = if dist == 0 {
                length
            } else {
                let bound = (f64::from(length) / (f64::from(dist) + 0.25)) as u32;
                dice.below(bound) as i32
            };
            if !matches!(
                view.cell([dx, -2, dz]),
                Cell::Soil | Cell::Solid | Cell::Log
            ) {
                spike = 0;
            }
            for k in 0..spike {
                let at = [dx, -1 + k, dz];
                if view.cell(at) == Cell::Air {
                    out.push((at, "minecraft:stone"));
                }
            }
        }
    }
    Some(out)
}
