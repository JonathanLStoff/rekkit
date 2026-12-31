use mod_api::*;

pub fn put(chunk: &mut dyn ChunkAccess, block: Option<BlockKey>, pos: [i32; 3]) {
    if let Some(block) = block {
        let state = chunk.state(block);
        chunk.set_block(pos, state);
    }
}

fn unit(random: &mut dyn FnMut(u32) -> u32) -> f64 {
    f64::from(random(1 << 24)) / f64::from(1u32 << 24)
}

pub fn crown(
    bx: i32,
    bz: i32,
    base: i32,
    height: i32,
    trunk: i32,
    random: &mut dyn FnMut(u32) -> u32,
) -> Vec<([i32; 3], i32)> {
    let mut nodes = vec![([bx, base + height - 3, bz], base + trunk)];
    let (h, r) = (f64::from(height), 0.5 * f64::from(height));
    for i in (0..=height - 3).rev() {
        if f64::from(i) < 0.75 * h {
            break;
        }
        let d = (f64::from(i) - r).abs();
        let f = 0.5 * (r * r - d * d).max(0.0).sqrt();
        for _ in 0..4 {
            let a = 0.2 * f * (3.0 + unit(random));
            let angle = unit(random) * 2.0 * std::f64::consts::PI;
            let x = (a * angle.sin() + f64::from(bx) + 0.5).floor() as i32;
            let z = (a * angle.cos() + f64::from(bz) + 0.5).floor() as i32;
            nodes.push(([x, base + i, z], base + i - 2));
        }
    }
    nodes
}

pub fn leaves(chunk: &mut dyn ChunkAccess, block: Option<BlockKey>, c: [i32; 3]) {
    for y in [c[1], c[1] + 2] {
        for dx in -2..=1 {
            for dz in -2..=1 {
                if !((dx == -2 || dx == 1) && (dz == -2 || dz == 1)) {
                    put(chunk, block, [c[0] + dx, y, c[2] + dz]);
                }
            }
        }
    }
    for dx in -3..=2 {
        for dz in -3..=2 {
            if !((dx == -3 || dx == 2) && (dz == -3 || dz == 2)) {
                put(chunk, block, [c[0] + dx, c[1] + 1, c[2] + dz]);
            }
        }
    }
}
