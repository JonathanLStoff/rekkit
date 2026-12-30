use crate::world::{Pos, CELL_BUDGET};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const MARKER: &str = "blood_magic:large_bloodstone_brick";

const REACH: i32 = 99;

pub fn save(
    saver: Pos,
    state: &mut dyn FnMut(Pos) -> Option<String>,
) -> Result<(Value, usize), &'static str> {
    let at = |offset: Pos| [0, 1, 2].map(|i| saver[i].saturating_add(offset[i]));
    let mut low = [0; 3];
    let mut high = [0; 3];
    for axis in 0..3 {
        for (sign, end) in [(-1, &mut low[axis]), (1, &mut high[axis])] {
            let distance = (1..=REACH)
                .find(|i| {
                    let mut offset = [0; 3];
                    offset[axis] = sign * i;
                    state(at(offset)).is_some_and(|s| s.split('[').next() == Some(MARKER))
                })
                .unwrap_or(1);
            *end = sign * (distance - 1);
        }
    }

    let cells: u64 = (0..3).map(|i| (high[i] - low[i] + 1) as u64).product();
    if cells > u64::from(CELL_BUDGET) {
        return Err("the marked area is too large");
    }
    let mut sets: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut count = 0;
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                let block = state(at([x, y, z])).ok_or("part of the area is not loaded")?;
                if matches!(
                    block.as_str(),
                    "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
                ) {
                    continue;
                }
                sets.entry(block)
                    .or_default()
                    .push(json!({"xCoord": x, "yCoord": y, "zCoord": z}));
                count += 1;
            }
        }
    }

    let block_list: Vec<Value> = sets
        .into_iter()
        .map(|(id, positions)| {
            json!({"blockid": id, "metadata": [0, 0, 0, 0], "positions": positions})
        })
        .collect();
    let schematic = json!({
        "doorX": 0, "doorZ": 0, "doorY": 0, "buildingTier": 0, "buildingType": 0, "blockList": block_list,
    });
    Ok((schematic, count))
}
