//! The liquids pipes carry (`FluidClassVanilla`) and how one shows in a pipe (`TilePipeRenderer`).

use crate::render::moving::Quad;

/// A block of liquid.
pub const BLOCK: i32 = 1000;
/// Ticks between two goes of a grate.
pub const GRATE_EVERY: i64 = 5;
/// The pressure a grate needs to work.
pub const GRATE_PRESSURE: i32 = 100;

/// Each liquid's number (the block id it had), block, sprite and tint.
const LIQUIDS: [(i32, &str, &str, u32); 2] = [
    (9, "minecraft:water", "block/water_still", 0x003F_76E4),
    (11, "minecraft:lava", "block/lava_still", 0x00FF_FFFF),
];

pub fn number(block: &str) -> i32 {
    let found = LIQUIDS.iter().find(|l| l.1 == block);
    found.map_or(0, |l| l.0)
}

pub fn block(number: i32) -> Option<&'static str> {
    LIQUIDS.iter().find(|l| l.0 == number).map(|l| l.1)
}

/// The sprite and tint a liquid is drawn with.
pub fn sprite(number: i32) -> Option<(&'static str, u32)> {
    LIQUIDS.iter().find(|l| l.0 == number).map(|l| (l.2, l.3))
}

/// Steps a level is shown in.
const STEPS: i32 = 16;

/// A liquid and its level in one number, coarse enough not to be sent at every tick.
pub fn shown(number: i32, level: i32) -> i32 {
    let step = (level.min(BLOCK) * STEPS + BLOCK - 1) / BLOCK;
    if step > 0 {
        number * (STEPS + 1) + step
    } else {
        0
    }
}

/// The liquid and level of `shown`.
pub fn seen(shown: i32) -> (i32, i32) {
    let step = shown % (STEPS + 1);
    (shown / (STEPS + 1), step * BLOCK / STEPS)
}

/// The faces of the liquid at `level` in a pipe joined on the sides `joined`, a bit for each
/// direction: a column up and down, and a filled trough along the others.
pub fn inside(joined: u8, level: i32) -> Vec<Quad> {
    let full = (level as f32 / BLOCK as f32).clamp(0.0, 1.0);
    let mut out = Vec::new();
    if full <= 0.0 {
        return out;
    }
    for axis in [1, 2, 0] {
        // Down and up, north and south, west and east.
        let bits = joined >> [4, 0, 2][axis] & 3;
        if bits == 0 {
            continue;
        }
        let (mut lo, mut hi) = ([0.376_f32; 3], [0.624_f32; 3]);
        lo[axis] = if bits & 1 != 0 { 0.0 } else { 0.5 };
        hi[axis] = if bits & 2 != 0 { 1.0 } else { 0.5 };
        if axis == 1 {
            for i in [0, 2] {
                (lo[i], hi[i]) = (0.5 - 0.124 * full, 0.5 + 0.124 * full);
            }
        } else {
            hi[1] = 0.376 + 0.248 * full;
        }
        for across in (0..3).filter(|&i| i != axis) {
            let third = 3 - axis - across;
            for far in [false, true] {
                let at = if far { hi[across] } else { lo[across] };
                let corner = |a: bool, t: bool| {
                    let mut p = [0.0; 3];
                    p[across] = at;
                    p[axis] = if a { hi[axis] } else { lo[axis] };
                    p[third] = if t { hi[third] } else { lo[third] };
                    p
                };
                let mut quad = [
                    corner(false, false),
                    corner(true, false),
                    corner(true, true),
                    corner(false, true),
                ];
                // Against the clock as seen from outside.
                let clockwise = (axis + 1) % 3 == third;
                if clockwise != far {
                    quad = [quad[3], quad[2], quad[1], quad[0]];
                }
                let along = [lo[axis], hi[axis]].map(|c| c * 16.0);
                let side = [lo[third], hi[third]].map(|c| c * 16.0);
                out.push((quad, [side[0], along[0], side[1], along[1]]));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::pipe::{flow, FluidBuffer};

    #[test]
    fn faces_look_outward() {
        for joined in 1..64 {
            let quads = inside(joined, 700);
            assert_eq!(quads.len() % 4, 0);
            for faces in quads.chunks(4) {
                let all: Vec<[f32; 3]> = faces.iter().flat_map(|f| f.0).collect();
                let mid: [f32; 3] = std::array::from_fn(|i| {
                    all.iter().map(|p| p[i]).sum::<f32>() / all.len() as f32
                });
                for ([a, b, c, _], _) in faces {
                    let e: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
                    let f: [f32; 3] = std::array::from_fn(|i| c[i] - b[i]);
                    let n = [
                        e[1] * f[2] - e[2] * f[1],
                        e[2] * f[0] - e[0] * f[2],
                        e[0] * f[1] - e[1] * f[0],
                    ];
                    let out: f32 = (0..3).map(|i| n[i] * (a[i] - mid[i])).sum();
                    assert!(out > 0.0, "{joined:06b}");
                }
            }
        }
        assert!(inside(3, 0).is_empty());
        assert_eq!(seen(shown(11, 1000)), (11, 1000));
        assert_eq!(seen(shown(9, 3)), (9, 62));
        assert_eq!(shown(9, 0), 0);
    }

    #[test]
    fn a_block_comes_through_a_pipe() {
        // Outlet at 1000, a pipe a step below, a grate a step below that.
        let water = number("minecraft:water");
        let mut run = [FluidBuffer::default(); 3];
        run[0].add_level(water, BLOCK);
        let push = [1000, 999, 998];
        for tick in 1..200 {
            for i in 0..2 {
                let (a, b) = run.split_at_mut(i + 1);
                flow((push[i], &mut a[i]), (push[i + 1], &mut b[0]), tick);
            }
        }
        assert_eq!(run[2].get_level(200), BLOCK);
        assert_eq!(block(run[2].fluid_type), Some("minecraft:water"));
        assert_eq!(FluidBuffer::read(&run[2].text()), run[2]);
        assert_eq!(FluidBuffer::read("x"), FluidBuffer::default());
    }
}
