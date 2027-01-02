use super::terrain::{column_floor, key};
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use mod_api::*;

pub const BLOCKS: &[&str] = &[
    "minecraft:cobblestone",
    "minecraft:mossy_cobblestone",
    "minecraft:air",
];

const WIDTH: i32 = 7;
const HEIGHT: i32 = 5;
const DEPTH_BELOW_GROUND: i32 = 4;
const ENTRANCE_Z: i32 = 3;

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, random: &mut dyn FnMut(u32) -> u32) {
    if !spec.features.contains(&Feature::Dungeons) || random(4) != 0 {
        return;
    }
    let (Some(stone), Some(moss), Some(air)) = (
        key("minecraft:cobblestone"),
        key("minecraft:mossy_cobblestone"),
        key("minecraft:air"),
    ) else {
        return;
    };
    let base = chunk.min_y();
    let top = base.saturating_add(chunk.height());
    let pos = chunk.pos();
    let x0 = pos.x * 16 + random(10) as i32;
    let z0 = pos.z * 16 + random(10) as i32;
    let floor = column_floor(spec, chunk.seed(), x0 + WIDTH / 2, z0 + WIDTH / 2);
    let y0 = floor.saturating_sub(DEPTH_BELOW_GROUND);
    if y0 <= spec.sea.saturating_add(1)
        || y0 < base.saturating_add(2)
        || y0.saturating_add(HEIGHT) > top
    {
        return;
    }
    for dx in 0..WIDTH {
        for dz in 0..WIDTH {
            for dy in 0..HEIGHT {
                let wall = dx == 0 || dx == WIDTH - 1 || dz == 0 || dz == WIDTH - 1;
                let block = if dy == 0 {
                    moss
                } else if dy == HEIGHT - 1 || wall {
                    stone
                } else {
                    air
                };
                let open = dx == 0 && dz == ENTRANCE_Z && (dy == 1 || dy == 2);
                let block = if open { air } else { block };
                let state = chunk.state(block);
                chunk.set_block([x0 + dx, y0 + dy, z0 + dz], state);
            }
        }
    }
}
