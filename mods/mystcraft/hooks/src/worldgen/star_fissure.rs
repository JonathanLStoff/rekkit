use super::terrain::{chunk_state, clear, column_floor, key, roll};
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use mod_api::*;

pub const BLOCKS: &[&str] = &["mystcraft:starfissure"];

const SALT: i64 = 0x5354_4152;
const SKY_TOP: i32 = 128;

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, _random: &mut dyn FnMut(u32) -> u32) {
    let pos = chunk.pos();
    if (pos.x, pos.z) != (0, 0) || !spec.features.contains(&Feature::StarFissure) {
        return;
    }
    let Some(block) = key("mystcraft:starfissure") else {
        return;
    };
    let mut state = chunk_state(chunk.seed(), spec.seed ^ SALT, 0, 0);
    let rows = 10 + roll(&mut state, 8) as i32;
    let mut z = 4;
    for x in 0..rows {
        for dz in 0..2 {
            let ground = column_floor(spec, chunk.seed(), x, z + dz);
            let fissure = chunk.state(block);
            chunk.set_block([x, ground, z + dz], fissure);
            for y in ground + 1..=SKY_TOP {
                clear(chunk, [x, y, z + dz]);
            }
        }
        z = (z + roll(&mut state, 3) as i32 - 1).clamp(0, 13);
    }
}
