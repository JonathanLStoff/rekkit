use crate::trees::{Cell, Dice, Pos, View};
use crate::world::small::canopy_mushroom::Props;

fn rand_stone(dice: &mut dyn Dice, n: u32) -> &'static str {
    if dice.below(n) == 0 {
        "minecraft:mossy_cobblestone"
    } else {
        "minecraft:stone"
    }
}

pub fn plan(view: &dyn View, dice: &mut dyn Dice) -> Option<Vec<(Pos, &'static str, Props)>> {
    for x in 0..=4 {
        for y in 0..=6 {
            for z in 0..=5 {
                if !matches!(view.cell([x, y, z]), Cell::Air | Cell::Plant) {
                    return None;
                }
            }
        }
    }
    let mut out = Vec::new();
    for x in 0..=6 {
        for z in 0..=6 {
            let block = if z == 0 || z == 6 {
                "minecraft:bricks"
            } else {
                "minecraft:mossy_cobblestone"
            };
            out.push(([x, 0, z], block, Props::new()));
        }
    }
    for y in 1..=2 {
        for x in 0..=6 {
            for z in 0..=6 {
                let rim = x == 0 || x == 6 || z == 0 || z == 6;
                let door = x == 3 && z == 0;
                if !rim || door {
                    continue;
                }
                let block = if x == 0 && (2..=4).contains(&z) {
                    "minecraft:bricks"
                } else {
                    rand_stone(dice, if y == 1 { 2 } else { 3 })
                };
                out.push(([x, y, z], block, Props::new()));
            }
        }
    }
    for x in 0..=6i32 {
        let rise = 3 - (x - 3).abs();
        let top = 3 + rise;
        let facing = if x < 3 { "west" } else { "east" };
        for z in 0..=6 {
            for y in 3..top {
                out.push(([x, y, z], "minecraft:oak_planks", Props::new()));
            }
            if rise == 3 {
                out.push(([x, top, z], "minecraft:oak_planks", Props::new()));
            } else {
                out.push((
                    [x, top, z],
                    "minecraft:oak_stairs",
                    vec![("facing", facing)],
                ));
            }
        }
    }
    out.push(([3, 1, 3], "minecraft:spawner", Props::new()));
    Some(out)
}
