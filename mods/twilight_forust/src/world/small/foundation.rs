use crate::trees::{Cell, Dice, Pos, View};

pub fn plan(view: &dyn View, dice: &mut dyn Dice) -> Option<Vec<(Pos, &'static str)>> {
    let sx = 5 + dice.below(5) as i32;
    let sz = 5 + dice.below(5) as i32;
    for cx in 0..sx {
        for cz in 0..sz {
            for cy in 0..4 {
                if !matches!(view.cell([cx, cy, cz]), Cell::Air | Cell::Plant) {
                    return None;
                }
            }
        }
    }
    let last_x = sx - 1;
    let last_z = sz - 1;
    let mut out = Vec::new();
    for cx in 0..sx {
        for cz in 0..sz {
            if cx == 0 || cz == 0 || cx == last_x || cz == last_z {
                let ht = 1 + dice.below(4) as i32;
                for cy in 0..ht {
                    let alternate = dice.below((cy + 1) as u32) == 0;
                    let name = if alternate {
                        "minecraft:mossy_cobblestone"
                    } else {
                        "minecraft:stone"
                    };
                    out.push(([cx, cy - 1, cz], name));
                }
            } else if dice.below(3) != 0 {
                out.push(([cx, -1, cz], "minecraft:oak_planks"));
            }
        }
    }
    if dice.below(2) == 0 {
        for cx in 1..last_x {
            for cz in 1..last_z {
                out.push(([cx, -3, cz], "minecraft:air"));
                out.push(([cx, -4, cz], "minecraft:air"));
            }
        }
        let cx = 1 + dice.below((sx - 1) as u32) as i32;
        let cz = 1 + dice.below((sz - 1) as u32) as i32;
        out.push(([cx, -4, cz], "minecraft:chest"));
    }
    Some(out)
}
