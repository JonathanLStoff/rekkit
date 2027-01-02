use super::noise::{lerp, Noises};
use super::random::LayerRng;
use super::{Atlas, Biome};
use crate::structures::{grid, Kind};
use std::f64::consts::PI;

pub const SEA: i32 = 32;
const SEARCH: i32 = 3;
const HILL_BASE_CLOSING: i32 = 7;
const HEIGHT: usize = 128;
const COLUMNS: usize = 256;
const GRID: usize = 9;
const SAMPLES: usize = 5;
const VERTICAL: usize = 9;
const SURFACE_SALT: u64 = 0x7E11;
const GLACIER_ICE: usize = 33;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Air,
    Water,
    Ice,
    Stone,
    Dirt,
    Grass,
    Podzol,
    Mycelium,
    Sand,
    Sandstone,
    Gravel,
    Snow,
    Bedrock,
}

pub struct ChunkShape {
    blocks: Vec<Block>,
    heights: Vec<i32>,
}

impl ChunkShape {
    pub fn block(&self, x: usize, y: usize, z: usize) -> Block {
        self.blocks
            .get((x * 16 + z) * HEIGHT + y)
            .copied()
            .unwrap_or(Block::Air)
    }

    pub fn height(&self, x: usize, z: usize) -> i32 {
        self.heights.get(x * 16 + z).copied().unwrap_or(0)
    }
}

#[derive(Clone, Copy)]
struct Land {
    base: f64,
    scale: f64,
    detail: f64,
}

pub fn fill(atlas: &Atlas, chunk_x: i32, chunk_z: i32) -> ChunkShape {
    let grid = atlas.biomes(chunk_x * 4 - 2, chunk_z * 4 - 2, GRID, GRID);
    let noises = Noises::new(atlas.seed());
    let rng = LayerRng::new(atlas.seed(), SURFACE_SALT);
    let (ox, oz) = (chunk_x * 16, chunk_z * 16);
    let dens = density_grid(&noises, &grid, ox, oz);
    let mut blocks = vec![Block::Air; COLUMNS * HEIGHT];
    let mut heights = Vec::with_capacity(COLUMNS);
    for (c, column) in blocks.chunks_mut(HEIGHT).enumerate() {
        let (bx, bz) = (c / 16, c % 16);
        let (wx, wz) = (ox + bx as i32, oz + bz as i32);
        for (y, slot) in column.iter_mut().enumerate() {
            let d = interpolate(&dens, bx, y, bz);
            *slot = if d > 0.0 {
                Block::Stone
            } else if (y as i32) < SEA {
                Block::Water
            } else {
                Block::Air
            };
        }
        let biome = cell(&grid, bx / 4 + 2, bz / 4 + 2);
        let stone = noises.surface.sample(f64::from(wx), 0.0, f64::from(wz));
        let depth = (stone / 3.0 + 3.0 + rng.unit(wx, wz) * 0.25) as i32;
        let sand = rng.below(wx, wz, 3) as i32;
        let bedrock = rng.below(wx, wz, 5) as usize;
        let top = surface(column, biome, depth, sand, bedrock);
        heights.push(shape(atlas, chunk_x, chunk_z, wx, wz, column, top));
    }
    ChunkShape { blocks, heights }
}

pub fn biome_name(biome: Biome) -> &'static str {
    match biome {
        Biome::Lake => "twilight_lake",
        Biome::TwilightForest => "twilight_forest",
        Biome::DenseForest => "dense_twilight_forest",
        Biome::Highlands => "highlands",
        Biome::Mushrooms => "mushrooms",
        Biome::Swamp => "twilight_swamp",
        Biome::Stream => "twilight_stream",
        Biome::Snow => "snowy_forest",
        Biome::Glacier => "glacier",
        Biome::Clearing => "twilight_clearing",
        Biome::ClearingBorder => "clearing_border",
        Biome::LakeBorder => "lake_border",
        Biome::DeepMushrooms => "lots_of_mushrooms",
        Biome::MajorFeature => "major_feature",
        Biome::MinorFeature => "minor_feature",
        Biome::DarkForest => "dark_forest",
        Biome::EnchantedForest => "enchanted_forest",
        Biome::FireSwamp => "fire_swamp",
    }
}

pub fn hill_height(size: i32, dist: f64) -> i32 {
    let diam = f64::from((2 * size + 1) * 16);
    if dist >= diam / 2.0 {
        return 0;
    }
    ((dist / diam * PI).cos() * diam / 3.0) as i32
}

pub fn cave_floor(hollow: i32) -> i32 {
    SEA - 3 - hollow / 8
}

pub fn cave_base(size: i32) -> i32 {
    let hollow = hill_height(size, 0.0) - 4 - size;
    cave_floor(hollow) + 3
}

fn shape(
    atlas: &Atlas,
    chunk_x: i32,
    chunk_z: i32,
    wx: i32,
    wz: i32,
    column: &mut [Block],
    top: i32,
) -> i32 {
    let seed = atlas.seed() as u64;
    let mut best: Option<(i64, Kind)> = None;
    for gx in chunk_x - SEARCH..=chunk_x + SEARCH {
        for gz in chunk_z - SEARCH..=chunk_z + SEARCH {
            if !grid::is_centre([gx, gz]) {
                continue;
            }
            let (sx, sz) = (gx * 16 + 8, gz * 16 + 8);
            let biome = biome_name(atlas.biome_at(sx, sz));
            let Some(kind) = grid::feature(seed, [gx, gz], biome) else {
                continue;
            };
            let (dx, dz) = (i64::from(wx - sx), i64::from(wz - sz));
            let d2 = dx * dx + dz * dz;
            if best.is_none_or(|(b, _)| d2 < b) {
                best = Some((d2, kind));
            }
        }
    }
    let Some((d2, kind)) = best else {
        return top;
    };
    let dist = (d2 as f64).sqrt();
    match kind {
        Kind::HollowHill1 => hill(column, top, 1, dist),
        Kind::HollowHill2 => hill(column, top, 2, dist),
        Kind::HollowHill3 => hill(column, top, 3, dist),
        Kind::HydraLair => hill(column, top, 2, dist),
        Kind::HedgeMaze | Kind::NagaCourtyard | Kind::QuestGrove => level(column, top, 1, dist),
        Kind::LichTower | Kind::Labyrinth => level(column, top, 2, dist),
        Kind::DarkTower | Kind::HollowTree | Kind::LeafSphere => top,
    }
}

fn hill(column: &mut [Block], top: i32, size: i32, dist: f64) -> i32 {
    let h = hill_height(size, dist);
    if h <= 0 {
        return top;
    }
    let hollow = h - 4 - size;
    let floor = cave_floor(hollow);
    let roof = if hollow > 0 { floor + hollow } else { floor };
    let closing = cave_base(size) + HILL_BASE_CLOSING;
    let target = (top + h)
        .max(roof + 2)
        .max(closing + 2)
        .min(HEIGHT as i32 - 1);
    for slot in column
        .iter_mut()
        .take(target as usize)
        .skip(top.max(0) as usize)
    {
        *slot = Block::Stone;
    }
    if hollow > 0 {
        column[floor as usize] = Block::Stone;
        for slot in column
            .iter_mut()
            .take(roof as usize + 1)
            .skip(floor as usize + 1)
        {
            *slot = Block::Air;
        }
    }
    target
}

fn level(column: &mut [Block], top: i32, size: i32, dist: f64) -> i32 {
    let boundary = f64::from((2 * size + 1) * 8 - 8);
    let squish = ((dist - boundary) / 8.0).clamp(0.0, 1.0);
    let target = ((f64::from(SEA + 1)) * (1.0 - squish) + f64::from(top) * squish).round() as i32;
    let target = target.clamp(0, HEIGHT as i32 - 1);
    if target > top {
        for slot in column
            .iter_mut()
            .take(target as usize)
            .skip(top.max(0) as usize)
        {
            *slot = Block::Stone;
        }
    } else {
        for slot in column.iter_mut().take(top as usize).skip(target as usize) {
            *slot = Block::Air;
        }
    }
    target
}

fn cell(grid: &[Biome], i: usize, j: usize) -> Biome {
    grid.get(j * GRID + i)
        .copied()
        .unwrap_or(Biome::TwilightForest)
}

fn density_grid(noises: &Noises, grid: &[Biome], ox: i32, oz: i32) -> Vec<f64> {
    let mut out = Vec::with_capacity(SAMPLES * SAMPLES * VERTICAL);
    for n in 0..SAMPLES * SAMPLES {
        let (i, j) = (n % SAMPLES, n / SAMPLES);
        let land = land(noises, grid, ox, oz, i, j);
        let wx = f64::from(ox + 4 * i as i32);
        let wz = f64::from(oz + 4 * j as i32);
        for k in 0..VERTICAL {
            out.push(density(noises, land, wx, wz, k));
        }
    }
    out
}

fn land(noises: &Noises, grid: &[Biome], ox: i32, oz: i32, i: usize, j: usize) -> Land {
    let centre = cell(grid, i + 2, j + 2);
    let (mut weight, mut height, mut variation) = (0.0, 0.0, 0.0);
    for dj in 0..SAMPLES {
        for di in 0..SAMPLES {
            let other = cell(grid, i + di, j + dj);
            let dx = di as f64 - 2.0;
            let dz = dj as f64 - 2.0;
            let mut w = 10.0 / (dx * dx + dz * dz + 0.2).sqrt();
            if other.base_height() > centre.base_height() {
                w *= 0.5;
            }
            weight += w;
            height += w * other.base_height();
            variation += w * other.variation();
        }
    }
    let wx = f64::from(ox + 4 * i as i32);
    let wz = f64::from(oz + 4 * j as i32);
    Land {
        base: (4.0 * height / weight - 1.0) / 8.0,
        scale: 0.9 * variation / weight + 0.1,
        detail: offset(noises.offset.sample(wx, 0.0, wz)),
    }
}

fn offset(raw: f64) -> f64 {
    let scaled = if raw < 0.0 { raw * 0.3 } else { raw };
    let shifted = scaled * 3.0 - 2.0;
    if shifted < 0.0 {
        (shifted / 2.0).max(-1.0) / 1.4 / 2.0
    } else {
        shifted.min(1.0) / 8.0
    }
}

fn density(noises: &Noises, land: Land, wx: f64, wz: f64, k: usize) -> f64 {
    let y = k as f64 * 16.0;
    let first = noises.first.sample(wx, y, wz) * 4.0;
    let second = noises.second.sample(wx, y, wz) * 4.0;
    let pick = ((noises.selector.sample(wx, y, wz) + 1.0) * 0.5).clamp(0.0, 1.0);
    let base = lerp(first, second, pick);
    let mean = (land.base + 0.2 * land.detail) * 9.0 / 16.0;
    let centre = 4.5 + 4.0 * mean;
    let mut slope = (k as f64 - centre) * 12.0 / land.scale;
    if slope < 0.0 {
        slope *= 4.0;
    }
    let d = base - slope;
    if k < 6 {
        d
    } else {
        lerp(d, -10.0, (k as f64 - 5.0) / 3.0)
    }
}

fn interpolate(dens: &[f64], bx: usize, y: usize, bz: usize) -> f64 {
    let (i, j, k) = (bx / 4, bz / 4, y / 16);
    let tx = (bx % 4) as f64 / 4.0;
    let tz = (bz % 4) as f64 / 4.0;
    let ty = (y % 16) as f64 / 16.0;
    let at = |di: usize, dj: usize, dk: usize| {
        dens.get(((j + dj) * SAMPLES + i + di) * VERTICAL + k + dk)
            .copied()
            .unwrap_or(0.0)
    };
    let face = |dk: usize| {
        lerp(
            lerp(at(0, 0, dk), at(1, 0, dk), tx),
            lerp(at(0, 1, dk), at(1, 1, dk), tx),
            tz,
        )
    };
    lerp(face(0), face(1), ty)
}

fn surface(column: &mut [Block], biome: Biome, depth: i32, sand: i32, bedrock: usize) -> i32 {
    let top = if depth <= 0 {
        Block::Air
    } else {
        biome.top().block()
    };
    let under = if depth <= 0 {
        Block::Stone
    } else {
        biome.filler().block()
    };
    let mut ground = None;
    let mut left = 0;
    for (y, slot) in column.iter_mut().enumerate().rev() {
        if *slot != Block::Stone {
            continue;
        }
        match ground {
            None => {
                ground = Some(y);
                *slot = if y as i32 >= SEA - 1 { top } else { under };
                left = depth;
            }
            Some(_) if left > 0 => {
                left -= 1;
                *slot = under;
                if left == 0 && under == Block::Sand {
                    left = sand;
                    *slot = Block::Sandstone;
                }
            }
            Some(_) => {}
        }
    }
    let Some(first) = ground else {
        return 0;
    };
    if biome.temperature() < 0.15 && first < SEA as usize {
        if let Some(water) = column
            .get_mut(SEA as usize - 1)
            .filter(|b| **b == Block::Water)
        {
            *water = Block::Ice;
        }
    }
    if biome == Biome::Glacier {
        for slot in column.iter_mut().skip(first + 1).take(GLACIER_ICE) {
            if *slot == Block::Air {
                *slot = Block::Ice;
            }
        }
    }
    for slot in column.iter_mut().take(bedrock + 1) {
        *slot = Block::Bedrock;
    }
    first as i32 + 1
}
