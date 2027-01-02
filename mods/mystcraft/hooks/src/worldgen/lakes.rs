use super::terrain::{chunk_state, key, roll};
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use mod_api::*;

pub const BLOCKS: &[&str] = &["minecraft:water", "minecraft:lava", "minecraft:air"];

const WATER_SALT: i64 = 0x5741_5445;
const LAVA_SALT: i64 = 0x4c41_5641;
const REACH: i32 = 2;
const BOX: i32 = 8;

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, _random: &mut dyn FnMut(u32) -> u32) {
    if spec.features.contains(&Feature::Lakes) {
        scatter(spec, chunk, "minecraft:water", 4, WATER_SALT, false);
    }
}

pub fn place_lava(
    spec: &AgeSpec,
    chunk: &mut dyn ChunkAccess,
    _random: &mut dyn FnMut(u32) -> u32,
) {
    if spec.features.contains(&Feature::LavaLakes) {
        scatter(spec, chunk, "minecraft:lava", 8, LAVA_SALT, true);
    }
}

fn scatter(
    spec: &AgeSpec,
    chunk: &mut dyn ChunkAccess,
    liquid: &str,
    odds: u32,
    salt: i64,
    lava: bool,
) {
    let (Some(fluid), Some(air)) = (key(liquid), key("minecraft:air")) else {
        return;
    };
    let pos = chunk.pos();
    let (left, top) = (pos.x * 16, pos.z * 16);
    for ox in pos.x - REACH..=pos.x + REACH {
        for oz in pos.z - REACH..=pos.z + REACH {
            let mut state = chunk_state(chunk.seed(), spec.seed ^ salt, ox, oz);
            if roll(&mut state, odds) != 0 {
                continue;
            }
            let cx = ox * 16 + 8 + roll(&mut state, 16) as i32;
            let cz = oz * 16 + 8 + roll(&mut state, 16) as i32;
            let cy = if lava {
                let depth = 8 + roll(&mut state, 248);
                roll(&mut state, depth) as i32
            } else {
                roll(&mut state, 256) as i32
            };
            if lava && cy >= spec.sea && roll(&mut state, 10) != 0 {
                continue;
            }
            if cx + BOX < left || cx - BOX > left + 15 || cz + BOX < top || cz - BOX > top + 15 {
                continue;
            }
            let count = 4 + roll(&mut state, 4);
            let mut blobs = Vec::with_capacity(count as usize);
            for _ in 0..count {
                let centre = [
                    cx + roll(&mut state, 9) as i32 - 4,
                    cy + roll(&mut state, 3) as i32 - 1,
                    cz + roll(&mut state, 9) as i32 - 4,
                ];
                let radius = [
                    3.0 + f64::from(roll(&mut state, 3)),
                    2.0 + f64::from(roll(&mut state, 2)),
                    3.0 + f64::from(roll(&mut state, 3)),
                ];
                blobs.push((centre, radius));
            }
            for x in (cx - BOX).max(left)..=(cx + BOX).min(left + 15) {
                for z in (cz - BOX).max(top)..=(cz + BOX).min(top + 15) {
                    for y in cy - BOX / 2..=cy + BOX / 2 {
                        if !inside(&blobs, [x, y, z]) {
                            continue;
                        }
                        let block = if y <= cy { fluid } else { air };
                        let value = chunk.state(block);
                        chunk.set_block([x, y, z], value);
                    }
                }
            }
        }
    }
}

fn inside(blobs: &[([i32; 3], [f64; 3])], p: [i32; 3]) -> bool {
    blobs.iter().any(|(c, r)| {
        let d = [0, 1, 2].map(|a| f64::from(p[a] - c[a]) / r[a]);
        d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= 1.0
    })
}
