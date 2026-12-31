use super::terrain::{chunk_state, clear, key, roll, seed};
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use mod_api::*;

pub const BLOCKS: &[&str] = &["minecraft:air"];

const TENDRIL_SALT: i64 = 0x5445_4e44;
const CUT: f64 = 76.0;
const CUT_SPREAD: f64 = 8.0;
const OCTAVES: u64 = 7;
const REACH: i32 = 3;
const TUNNEL_STEPS: u32 = 112;

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, _random: &mut dyn FnMut(u32) -> u32) {
    if !spec.features.contains(&Feature::Skylands) {
        return;
    }
    let noise = seed(chunk.seed(), spec.seed);
    let pos = chunk.pos();
    let (floor, top) = (chunk.min_y(), chunk.min_y() + chunk.height());
    for dx in 0..16 {
        for dz in 0..16 {
            let (x, z) = (pos.x * 16 + dx, pos.z * 16 + dz);
            let cut = (CUT + CUT_SPREAD * fbm(noise, x, z)).trunc() as i32;
            for y in cut.max(floor)..top {
                clear(chunk, [x, y, z]);
            }
        }
    }
}

fn fbm(seed: u64, x: i32, z: i32) -> f64 {
    let (mut sum, mut total, mut amp, mut scale) = (0.0, 0.0, 1.0, 64.0);
    for octave in 0..OCTAVES {
        let salt = seed ^ octave.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        sum += amp * value(salt, f64::from(x) / scale, f64::from(z) / scale);
        total += amp;
        amp *= 0.5;
        scale *= 0.5;
    }
    sum / total
}

fn value(seed: u64, x: f64, z: f64) -> f64 {
    let (x0, z0) = (x.floor(), z.floor());
    let (tx, tz) = (smooth(x - x0), smooth(z - z0));
    let (ix, iz) = (x0 as i64, z0 as i64);
    let c = |dx: i64, dz: i64| lattice(seed, ix + dx, iz + dz);
    let top = c(0, 0) + (c(1, 0) - c(0, 0)) * tx;
    let bottom = c(0, 1) + (c(1, 1) - c(0, 1)) * tx;
    top + (bottom - top) * tz
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn lattice(seed: u64, x: i64, z: i64) -> f64 {
    let h = super::terrain::mix(
        seed ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (z as u64)
                .rotate_left(32)
                .wrapping_mul(0xC2B2_AE3D_27D4_EB4F),
    );
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

pub fn place_tendrils(
    spec: &AgeSpec,
    chunk: &mut dyn ChunkAccess,
    _random: &mut dyn FnMut(u32) -> u32,
) {
    let Some(filler) = spec.features.iter().find_map(|f| match f {
        Feature::Tendrils { filler } => Some(
            filler
                .as_ref()
                .map_or_else(|| "minecraft:air".to_owned(), |b| b.id.clone()),
        ),
        _ => None,
    }) else {
        return;
    };
    let Some(block) = key(&filler) else {
        return;
    };
    let pos = chunk.pos();
    for ox in pos.x - REACH..=pos.x + REACH {
        for oz in pos.z - REACH..=pos.z + REACH {
            let mut state = chunk_state(chunk.seed(), spec.seed ^ TENDRIL_SALT, ox, oz);
            let mut rng = |n: u32| roll(&mut state, n);
            let a = rng(40) + 1;
            let b = rng(a) + 1;
            let count = rng(b);
            if rng(15) != 0 {
                continue;
            }
            for _ in 0..count {
                let depth = rng(120) + 8;
                let mut at = [
                    ox * 16 + rng(16) as i32,
                    rng(depth) as i32,
                    oz * 16 + rng(16) as i32,
                ];
                let steps = TUNNEL_STEPS - rng(TUNNEL_STEPS);
                for _ in 0..steps {
                    let radius = 1.5 + f64::from(rng(21)) * 0.1;
                    carve(chunk, block, at, radius);
                    for axis in at.iter_mut() {
                        *axis += rng(3) as i32 - 1;
                    }
                }
            }
        }
    }
}

fn carve(chunk: &mut dyn ChunkAccess, block: BlockKey, c: [i32; 3], r: f64) {
    let vertical = 0.7 * r;
    let reach = r.ceil() as i32;
    let state = chunk.state(block);
    for dx in -reach..=reach {
        for dy in -reach..=reach {
            for dz in -reach..=reach {
                let (fx, fy, fz) = (f64::from(dx), f64::from(dy), f64::from(dz));
                if (fx * fx + fz * fz) / (r * r) + (fy * fy) / (vertical * vertical) <= 1.0 {
                    chunk.set_block([c[0] + dx, c[1] + dy, c[2] + dz], state);
                }
            }
        }
    }
}
