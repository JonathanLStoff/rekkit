pub fn saves_durability(reinforced: u8, rng: &mut dyn FnMut(u32) -> u32) -> bool {
    reinforced > 0 && rng(100) < u32::from(reinforced) * 10
}

pub fn plane(look: [f32; 3], radius: i32, depth: i32) -> Vec<[i32; 3]> {
    let axis = (0..3)
        .max_by(|&a, &b| look[a].abs().total_cmp(&look[b].abs()))
        .unwrap_or(1);
    let step = if look[axis] >= 0.0 { 1 } else { -1 };
    let (u, v) = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let mut out = Vec::new();
    for k in 0..=depth {
        for a in -radius..=radius {
            for b in -radius..=radius {
                let mut off = [0; 3];
                off[axis] = k * step;
                off[u] = a;
                off[v] = b;
                if off != [0, 0, 0] {
                    out.push(off);
                }
            }
        }
    }
    out
}

pub fn cube(radius: i32) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for x in -radius..=radius {
        for y in -radius..=radius {
            for z in -radius..=radius {
                if [x, y, z] != [0, 0, 0] {
                    out.push([x, y, z]);
                }
            }
        }
    }
    out
}
