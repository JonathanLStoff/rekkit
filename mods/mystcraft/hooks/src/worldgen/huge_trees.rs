use super::crystals::line;
use super::huge_tree_crown::{crown, leaves, put};
use super::terrain::{chunk_state, column_floor, key, roll};
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use mod_api::*;

pub const BLOCKS: &[&str] = &["minecraft:oak_log", "minecraft:oak_leaves"];

const SALT: i64 = 0x4855_4745;
const REACH: i32 = 3;
const CANOPY: i32 = 24;
const MIN_TRUNK: i32 = 25;

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, _random: &mut dyn FnMut(u32) -> u32) {
    if !spec.features.contains(&Feature::HugeTrees) {
        return;
    }
    let (Some(log), Some(leaf)) = (key("minecraft:oak_log"), key("minecraft:oak_leaves")) else {
        return;
    };
    let pos = chunk.pos();
    let (left, top) = (pos.x * 16, pos.z * 16);
    for ox in pos.x - REACH..=pos.x + REACH {
        for oz in pos.z - REACH..=pos.z + REACH {
            let mut state = chunk_state(chunk.seed(), spec.seed ^ SALT, ox, oz);
            let x = ox * 16 + roll(&mut state, 16) as i32 + 8;
            let z = oz * 16 + roll(&mut state, 16) as i32 + 8;
            if x + CANOPY < left || x - CANOPY > left + 15 {
                continue;
            }
            if z + CANOPY < top || z - CANOPY > top + 15 {
                continue;
            }
            let surface = column_floor(spec, chunk.seed(), x, z) + 1;
            let mut random = |n: u32| roll(&mut state, n);
            grow(chunk, [x, surface, z], log, leaf, &mut random);
        }
    }
}

fn grow(
    chunk: &mut dyn ChunkAccess,
    root: [i32; 3],
    log: BlockKey,
    leaf: BlockKey,
    random: &mut dyn FnMut(u32) -> u32,
) {
    let height = 20 + random(50) as i32;
    let (tx, ty, tz) = (root[0], root[1], root[2]);
    let base = (128 - height - random(16) as i32).max(ty);
    let trunk = (0.9 * f64::from(height)).floor() as i32;
    if trunk < MIN_TRUNK {
        return;
    }
    let nodes = crown(tx, tz, base, height, trunk, random);
    let top = base + trunk;
    let range = trunk / 4;
    let mut roots = Vec::new();
    for c in 0..range {
        let start = [tx + c % 2, ty + 1, tz + i32::from(c >= 3)];
        let end = [
            tx + random(9) as i32 - 4,
            ty - random((range + 1) as u32) as i32 - 3,
            tz + random(9) as i32 - 4,
        ];
        roots.push((start, end));
    }
    for (node, _) in &nodes {
        leaves(chunk, Some(leaf), *node);
    }
    for dx in 0..2 {
        for dz in 0..2 {
            for y in ty..=top {
                put(chunk, Some(log), [tx + dx, y, tz + dz]);
            }
        }
    }
    for (start, end) in roots {
        line(start, end, |p| put(chunk, Some(log), p));
    }
    for (node, attach) in nodes {
        line([tx, attach, tz], node, |p| put(chunk, Some(log), p));
    }
}
