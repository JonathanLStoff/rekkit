use super::terrain::{chunk_state, column_floor, key, roll};
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use mod_api::*;

pub const BLOCKS: &[&str] = &["minecraft:obsidian"];

const SALT: i64 = 0x4f42_454c;
const REACH: i32 = 2;
const HEIGHT: i32 = 12;

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, _random: &mut dyn FnMut(u32) -> u32) {
    if !spec.features.contains(&Feature::Obelisks) {
        return;
    }
    let Some(block) = key("minecraft:obsidian") else {
        return;
    };
    let pos = chunk.pos();
    let (left, top) = (pos.x * 16, pos.z * 16);
    for ox in pos.x - REACH..=pos.x + REACH {
        for oz in pos.z - REACH..=pos.z + REACH {
            let mut state = chunk_state(chunk.seed(), spec.seed ^ SALT, ox, oz);
            if roll(&mut state, 128) != 0 {
                continue;
            }
            let x = ox * 16 + 8 + roll(&mut state, 16) as i32;
            let z = oz * 16 + 8 + roll(&mut state, 16) as i32;
            let base = column_floor(spec, chunk.seed(), x, z);
            if x + 4 < left || x > left + 15 || z + 4 < top || z > top + 15 {
                continue;
            }
            for dx in 0..4 {
                for dz in 0..4 {
                    put(chunk, block, [x + dx, base, z + dz]);
                }
            }
            for y in base + 1..=base + HEIGHT {
                for dx in 1..=2 {
                    for dz in 1..=2 {
                        put(chunk, block, [x + dx, y, z + dz]);
                    }
                }
            }
        }
    }
}

fn put(chunk: &mut dyn ChunkAccess, block: BlockKey, pos: [i32; 3]) {
    let state = chunk.state(block);
    chunk.set_block(pos, state);
}
