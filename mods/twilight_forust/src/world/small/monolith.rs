use crate::trees::{Cell, Dice, Pos, View};

pub fn plan(view: &dyn View, dice: &mut dyn Dice) -> Option<Vec<(Pos, &'static str)>> {
    let ht = 10 + dice.below(10) as i32;
    let dir = dice.below(4);
    for dx in 0..2 {
        for dz in 0..2 {
            if !(0..ht).all(|dy| matches!(view.cell([dx, dy, dz]), Cell::Air | Cell::Plant)) {
                return None;
            }
        }
    }
    let quarter = ht * 3 / 4;
    let half = ht / 2;
    let heights = match dir {
        0 => [ht, quarter, quarter, half],
        1 => [half, ht, quarter, quarter],
        2 => [quarter, half, ht, quarter],
        _ => [quarter, quarter, half, ht],
    };
    let corners = [(0, 0), (1, 0), (0, 1), (1, 1)];
    let mut out = Vec::new();
    for (corner, &(dx, dz)) in corners.iter().enumerate() {
        for cy in 0..=heights[corner] {
            let name = if cy == ht {
                "minecraft:lapis_block"
            } else {
                "minecraft:obsidian"
            };
            out.push(([dx, cy - 1, dz], name));
        }
    }
    Some(out)
}
