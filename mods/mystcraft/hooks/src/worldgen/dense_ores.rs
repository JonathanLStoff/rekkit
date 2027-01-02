use super::terrain::{column_floor, key};
use ex::age::AgeSpec;
use mod_api::*;

pub const BLOCKS: &[&str] = &[
    "minecraft:coal_ore",
    "minecraft:iron_ore",
    "minecraft:gold_ore",
    "minecraft:redstone_ore",
    "minecraft:diamond_ore",
    "minecraft:lapis_ore",
];

const VEINS: &[(&str, u32, i32, i32, u32)] = &[
    ("minecraft:coal_ore", 10, 0, 127, 16),
    ("minecraft:iron_ore", 10, 0, 127, 12),
    ("minecraft:gold_ore", 4, 0, 41, 12),
    ("minecraft:redstone_ore", 6, 0, 20, 12),
    ("minecraft:diamond_ore", 4, 0, 20, 12),
    ("minecraft:lapis_ore", 4, 0, 20, 8),
];

const STONE_DEPTH: i32 = 8;

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, random: &mut dyn FnMut(u32) -> u32) {
    let pos = chunk.pos();
    let world = chunk.seed();
    let stone_top = |x: i32, z: i32| column_floor(spec, world, x, z) - STONE_DEPTH;
    for &(id, tries, lo, hi, size) in VEINS {
        let Some(block) = key(id) else {
            continue;
        };
        for _ in 0..tries {
            let x = pos.x * 16 + random(16) as i32;
            let z = pos.z * 16 + random(16) as i32;
            let y = lo + random((hi - lo + 1) as u32) as i32;
            vein(chunk, block, &stone_top, size, [x, y, z], random);
        }
    }
}

fn vein(
    chunk: &mut dyn ChunkAccess,
    block: BlockKey,
    stone_top: &dyn Fn(i32, i32) -> i32,
    size: u32,
    start: [i32; 3],
    random: &mut dyn FnMut(u32) -> u32,
) {
    let mut at = start;
    for _ in 0..size {
        if at[1] <= stone_top(at[0], at[2]) {
            let state = chunk.state(block);
            chunk.set_block(at, state);
        }
        for axis in at.iter_mut() {
            *axis += random(3) as i32 - 1;
        }
    }
}
