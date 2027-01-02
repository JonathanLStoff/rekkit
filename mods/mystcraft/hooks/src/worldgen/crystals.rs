use super::terrain::{chunk_state, column_floor, key, roll};
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use mod_api::*;

pub const BLOCKS: &[&str] = &["mystcraft:crystal", "minecraft:glowstone"];

const SALT: i64 = 0x4352_5953;
const REACH: i32 = 3;
const SPOT_RANGE: i32 = 24;

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, _random: &mut dyn FnMut(u32) -> u32) {
    let Some(glowstone) = spec.features.iter().find_map(|f| match f {
        Feature::Crystals { glowstone } => Some(*glowstone),
        _ => None,
    }) else {
        return;
    };
    let id = if glowstone {
        "minecraft:glowstone"
    } else {
        "mystcraft:crystal"
    };
    let Some(block) = key(id) else {
        return;
    };
    let pos = chunk.pos();
    let (left, right) = (pos.x * 16, pos.x * 16 + 15);
    let (top, bottom) = (pos.z * 16, pos.z * 16 + 15);
    for ox in pos.x - REACH..=pos.x + REACH {
        for oz in pos.z - REACH..=pos.z + REACH {
            let mut state = chunk_state(
                chunk.seed(),
                spec.seed ^ (SALT + i64::from(glowstone)),
                ox,
                oz,
            );
            if roll(&mut state, 8) != 0 {
                continue;
            }
            let x = ox * 16 + roll(&mut state, 16) as i32 + 8;
            let z = oz * 16 + roll(&mut state, 16) as i32 + 8;
            let base_y = column_floor(spec, chunk.seed(), x, z) - 2;
            if x + SPOT_RANGE < left || x - SPOT_RANGE > right {
                continue;
            }
            if z + SPOT_RANGE < top || z - SPOT_RANGE > bottom {
                continue;
            }
            let spokes = 1 + roll(&mut state, 3);
            for _ in 0..spokes {
                let angle =
                    (15.0 + 140.0 * f64::from(roll(&mut state, 65_536)) / 65_536.0).to_radians();
                let length = f64::from(6 + roll(&mut state, 7));
                let tip = [
                    x + (length * angle.cos()) as i32,
                    base_y + (length * angle.sin()) as i32,
                    z + roll(&mut state, 7) as i32 - 3,
                ];
                line([x, base_y, z], tip, |p| {
                    plus(chunk, block, p);
                });
            }
        }
    }
}

fn plus(chunk: &mut dyn ChunkAccess, block: BlockKey, p: [i32; 3]) {
    let state = chunk.state(block);
    for d in [
        [0, 0, 0],
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ] {
        chunk.set_block([p[0] + d[0], p[1] + d[1], p[2] + d[2]], state);
    }
}

pub fn line(a: [i32; 3], b: [i32; 3], mut at: impl FnMut([i32; 3])) {
    let delta = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let abs = delta.map(i32::abs);
    let dom = if abs[0] >= abs[1] && abs[0] >= abs[2] {
        0
    } else if abs[1] >= abs[2] {
        1
    } else {
        2
    };
    let steps = abs[dom];
    let sign = delta[dom].signum();
    for s in 0..=steps {
        let mut p = [0; 3];
        for axis in 0..3 {
            p[axis] = if axis == dom {
                a[axis] + s * sign
            } else if steps == 0 {
                a[axis]
            } else {
                (f64::from(a[axis])
                    + f64::from(s) * f64::from(delta[axis]) / f64::from(delta[dom])
                    + 0.5)
                    .floor() as i32
            };
        }
        at(p);
    }
}
