use crate::trees::{Cell, Dice, Pos, View};
use crate::world::small::canopy_mushroom::Props;

pub fn plan(view: &dyn View, dice: &mut dyn Dice) -> Option<Vec<(Pos, &'static str, Props)>> {
    let size: i32 = if dice.below(4) == 0 { 4 } else { 3 };
    for cx in 0..size {
        for cz in 0..size {
            if !(0..4).all(|cy| matches!(view.cell([cx, cy, cz]), Cell::Air | Cell::Plant)) {
                return None;
            }
        }
    }
    let last = size - 1;
    let mut out = Vec::new();
    for cx in 0..size {
        for cz in 0..size {
            let edge = cx == 0 || cz == 0 || cx == last || cz == last;
            let corner = (cx == 0 || cx == last) && (cz == 0 || cz == last);
            let ground = if edge {
                "minecraft:mossy_cobblestone"
            } else {
                "minecraft:water"
            };
            out.push(([cx, 0, cz], ground, Props::new()));
            if corner {
                out.push(([cx, 1, cz], "minecraft:oak_fence", Props::new()));
                out.push(([cx, 2, cz], "minecraft:oak_fence", Props::new()));
            }
            let roof = if edge {
                "minecraft:oak_slab"
            } else {
                "minecraft:oak_planks"
            };
            out.push(([cx, 3, cz], roof, Props::new()));
        }
    }
    let columns: &[[i32; 2]] = if size == 3 {
        &[[1, 1]]
    } else {
        &[[1, 1], [1, 2], [2, 1], [2, 2]]
    };
    let mut treasure_pending = size == 3;
    for &[cx, cz] in columns {
        for k in 1..=20 {
            let dy = -k;
            if !matches!(view.cell([cx, dy, cz]), Cell::Soil | Cell::Solid)
                || !matches!(
                    view.cell([cx, dy - 1, cz]),
                    Cell::Soil | Cell::Solid | Cell::Log
                )
            {
                break;
            }
            out.push(([cx, dy, cz], "minecraft:water", Props::new()));
            if treasure_pending && dy < -15 && dice.below(8) == 0 {
                treasure_pending = false;
                out.push(([cx + 1, dy, cz], "minecraft:water", Props::new()));
                out.push(([cx + 2, dy + 1, cz], "minecraft:air", Props::new()));
                out.push((
                    [cx + 2, dy, cz],
                    "minecraft:chest",
                    vec![("facing", "west")],
                ));
            }
        }
    }
    Some(out)
}
