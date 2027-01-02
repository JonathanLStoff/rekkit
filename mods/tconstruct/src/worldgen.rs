#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Node {
    Tiny,
    Small,
    Medium,
}

pub fn node_for(value: u32) -> Node {
    match value {
        11 => Node::Medium,
        0..=4 => Node::Tiny,
        _ => Node::Small,
    }
}

pub fn node_offsets(node: Node, draw: &mut dyn FnMut(u32) -> u32) -> Vec<[i32; 3]> {
    let mut cells = Vec::new();
    match node {
        Node::Medium => {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        if draw(4) == 0 {
                            cells.push([dx, dy, dz]);
                        }
                    }
                }
            }
            cells.extend(node_offsets(Node::Small, draw));
        }
        Node::Small | Node::Tiny => {
            let odds = if node == Node::Small { 2 } else { 4 };
            cells.push([0, 0, 0]);
            for side in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
                if draw(odds) == 0 {
                    cells.push(side);
                }
            }
            if node == Node::Small && draw(2) == 0 {
                cells.push([0, 1, 0]);
            }
        }
    }
    cells
}

pub const BODY_LAYERS: i32 = 13;
pub const TRIM_LAYERS: i32 = 3;

pub fn island_radii(draw: &mut dyn FnMut(u32) -> u32) -> (i32, i32) {
    (20 + draw(13) as i32, 20 + draw(13) as i32)
}

pub fn island_centre_y(ground: i32, draw: &mut dyn FnMut(u32) -> u32) -> i32 {
    ground + 50 + draw(50) as i32
}

pub fn in_footprint(dx: i32, dz: i32, rx: i32, rz: i32) -> bool {
    let (dx, dz, rx, rz) = (dx as i64, dz as i64, rx as i64, rz as i64);
    dx * dx * rz * rz + dz * dz * rx * rx <= rx * rx * rz * rz
}

pub fn body_keeps(dx: i32, dz: i32, layer: i32, rx: i32, rz: i32) -> bool {
    if layer >= TRIM_LAYERS {
        return in_footprint(dx, dz, rx, rz);
    }
    let inset = TRIM_LAYERS - layer;
    in_footprint(dx, dz, rx - inset, rz - inset)
}

pub const CHUNK: i32 = 16;
pub const ISLAND_REACH: i32 = 3;
pub const ISLAND_ODDS: u64 = 1450;
pub const UNDER_LAYERS: i32 = 8;
pub const UNDER_TRIM_ODDS: u32 = 100;
pub const UNDER_TRIM: u32 = 3;
pub const TUFTS: i64 = 128;
pub const TREES: i64 = 3;
pub const POOL_DEPTH: i32 = 4;
pub const TREE_MIN: i32 = 5;
pub const TREE_SPAN: u32 = 4;

pub fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn fold(start: u64, parts: &[i64]) -> u64 {
    parts.iter().fold(start, |h, &p| mix(h ^ mix(p as u64)))
}

pub fn roll(key: u64, parts: &[i64], n: u32) -> u32 {
    (fold(key, parts) % n as u64) as u32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Island {
    pub cx: i32,
    pub cz: i32,
    pub rx: i32,
    pub rz: i32,
    pub base: i32,
    pub key: u64,
}

pub fn island_of_chunk(seed: i64, chunk_x: i32, chunk_z: i32, sea: i32) -> Option<Island> {
    let key = fold(mix(seed as u64), &[chunk_x as i64, chunk_z as i64, 0x51]);
    if !key.is_multiple_of(ISLAND_ODDS) {
        return None;
    }
    let pick = |salt: i64, n: u32| roll(key, &[salt], n) as i32;
    let mut salt = 2_i64;
    let mut draw = |n: u32| {
        salt += 1;
        roll(key, &[salt], n)
    };
    let (rx, rz) = island_radii(&mut draw);
    let base = island_centre_y(sea, &mut draw);
    Some(Island {
        cx: chunk_x * CHUNK + pick(1, 16),
        cz: chunk_z * CHUNK + pick(2, 16),
        rx,
        rz,
        base,
        key,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Soil,
    Grass,
    Fluid,
    Air,
    Tuft,
    Trunk,
    Leaf,
}

fn inside_ellipsoid(p: [i32; 3], c: [i32; 3], r: [i32; 3]) -> bool {
    let d = [0, 1, 2].map(|i| (p[i] - c[i]) as i64);
    let r = r.map(|v| v as i64);
    d[0] * d[0] * r[1] * r[1] * r[2] * r[2]
        + d[1] * d[1] * r[0] * r[0] * r[2] * r[2]
        + d[2] * d[2] * r[0] * r[0] * r[1] * r[1]
        <= r[0] * r[0] * r[1] * r[1] * r[2] * r[2]
}

pub fn tree_cells(height: i32) -> Vec<([i32; 3], bool)> {
    let mut cells = Vec::new();
    for y in 0..height {
        cells.push(([0, y, 0], false));
    }
    for j in 0..4 {
        let y = height - j;
        let radius = j + 1;
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                let manhattan = dx.abs() + dz.abs();
                if manhattan > radius || (dx == 0 && dz == 0 && y < height) {
                    continue;
                }
                if j == 1 && manhattan == 1 {
                    continue;
                }
                cells.push(([dx, y, dz], true));
            }
        }
    }
    cells
}

pub fn island_writes(island: &Island) -> Vec<([i32; 3], Block)> {
    let Island {
        cx,
        cz,
        rx,
        rz,
        base,
        key,
    } = *island;
    let top = base + BODY_LAYERS - 1;
    let pool = top - POOL_DEPTH;
    let mut map = std::collections::BTreeMap::new();
    for dx in -rx..=rx {
        for dz in -rz..=rz {
            for layer in -UNDER_LAYERS..BODY_LAYERS {
                let pos = [cx + dx, base + layer, cz + dz];
                if layer >= 0 {
                    if body_keeps(dx, dz, layer, rx, rz) {
                        let block = if layer == BODY_LAYERS - 1 {
                            Block::Grass
                        } else {
                            Block::Soil
                        };
                        map.insert(pos, block);
                    }
                } else if in_footprint(dx, dz, rx + layer, rz + layer)
                    && roll(
                        key,
                        &[pos[0] as i64, pos[1] as i64, pos[2] as i64],
                        UNDER_TRIM_ODDS,
                    ) >= UNDER_TRIM
                {
                    map.insert(pos, Block::Soil);
                }
            }
        }
    }
    let blobs = 4 + roll(key, &[101], 4) as i64;
    let mut ellipsoids = Vec::new();
    for i in 0..blobs {
        let pick = |salt: i64, n: u32| roll(key, &[200 + i, salt], n) as i32;
        ellipsoids.push((
            [
                cx - 8 + pick(1, 16),
                pool + pick(2, 4),
                cz - 8 + pick(3, 16),
            ],
            [3 + pick(4, 4), 2 + pick(5, 3), 3 + pick(6, 4)],
        ));
    }
    for x in cx - 8..cx + 8 {
        for z in cz - 8..cz + 8 {
            for y in pool..pool + 8 {
                let p = [x, y, z];
                if ellipsoids.iter().any(|&(c, r)| inside_ellipsoid(p, c, r)) {
                    let block = if y - pool < POOL_DEPTH {
                        Block::Fluid
                    } else {
                        Block::Air
                    };
                    map.insert(p, block);
                }
            }
        }
    }
    for i in 0..TUFTS {
        let dx = roll(key, &[300 + i, 1], (2 * rx + 1) as u32) as i32 - rx;
        let dz = roll(key, &[300 + i, 2], (2 * rz + 1) as u32) as i32 - rz;
        let pos = [cx + dx, top, cz + dz];
        if map.get(&pos) == Some(&Block::Grass) {
            map.insert([pos[0], top + 1, pos[2]], Block::Tuft);
        }
    }
    for i in 0..TREES {
        let (sx, sz) = (rx - 4, rz - 4);
        let dx = roll(key, &[400 + i, 1], (2 * sx + 1) as u32) as i32 - sx;
        let dz = roll(key, &[400 + i, 2], (2 * sz + 1) as u32) as i32 - sz;
        if map.get(&[cx + dx, top, cz + dz]) != Some(&Block::Grass) {
            continue;
        }
        let height = TREE_MIN + roll(key, &[400 + i, 3], TREE_SPAN) as i32;
        for ([ox, oy, oz], leaf) in tree_cells(height) {
            let pos = [cx + dx + ox, top + 1 + oy, cz + dz + oz];
            if leaf {
                map.entry(pos).or_insert(Block::Leaf);
            } else {
                map.insert(pos, Block::Trunk);
            }
        }
    }
    map.into_iter().collect()
}
