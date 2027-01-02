use crate::trees::{add, Cell, Pos, View};

const PILLARS: [Pos; 8] = [
    [-3, 0, 0],
    [3, 0, 0],
    [0, 0, -3],
    [0, 0, 3],
    [-2, 0, -2],
    [2, 0, -2],
    [-2, 0, 2],
    [2, 0, 2],
];

pub fn plan(view: &dyn View) -> Option<Vec<(Pos, &'static str)>> {
    for cx in -3..=3 {
        for cz in -3..=3 {
            if !matches!(
                view.cell([cx, -1, cz]),
                Cell::Soil | Cell::Solid | Cell::Log
            ) {
                return None;
            }
            if !(0..5).all(|cy| matches!(view.cell([cx, cy, cz]), Cell::Air | Cell::Plant)) {
                return None;
            }
        }
    }
    let mut out = Vec::with_capacity(PILLARS.len() * 3);
    for pillar in PILLARS {
        for cy in 0..3 {
            out.push((add(pillar, [0, cy, 0]), "minecraft:mossy_cobblestone"));
        }
    }
    Some(out)
}
