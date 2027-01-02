use ex::age::AgeSpec;
use ex::age::spec::{BlockRef, Feature, Layout, Terrain};
use mod_api::*;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::RwLock;

const AIR: &str = "minecraft:air";
const BEDROCK: &str = "minecraft:bedrock";
const DEFAULT_FILL: &str = "minecraft:stone";
const NETHER_FILL: &str = "minecraft:netherrack";
const END_FILL: &str = "minecraft:end_stone";
const DEFAULT_SEA: &str = "minecraft:water";
const BEDROCK_SALT: i64 = 0x0BED_0C4B;
const LAVA_BELOW: i32 = 10;
const SURFACE_DEPTH: i32 = 3;
pub const SURFACE_BLOCKS: &[&str] = &[
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:sand",
    "minecraft:sandstone",
    "minecraft:red_sand",
    "minecraft:terracotta",
    "minecraft:mycelium",
    "minecraft:gravel",
    "minecraft:podzol",
    "minecraft:snow",
];

static KEYS: RwLock<BTreeMap<String, BlockKey>> = RwLock::new(BTreeMap::new());

pub fn remember(host: &dyn ServerHost, spec: &AgeSpec) {
    let Ok(mut keys) = KEYS.write() else {
        return;
    };
    let ids = [
        spec.sea_block.as_ref().map(|b| b.id.as_str()),
        spec.fill_block.as_ref().map(|b| b.id.as_str()),
        Some(AIR),
        Some(BEDROCK),
        Some(DEFAULT_FILL),
        Some(NETHER_FILL),
        Some(END_FILL),
        Some(DEFAULT_SEA),
    ];
    let features = [
        super::crystals::BLOCKS,
        super::dense_ores::BLOCKS,
        super::huge_trees::BLOCKS,
        super::lakes::BLOCKS,
        super::obelisks::BLOCKS,
        super::skylands::BLOCKS,
        super::star_fissure::BLOCKS,
        super::dungeons::BLOCKS,
        super::library::BLOCKS,
        SURFACE_BLOCKS,
    ];
    let feature_ids = features.into_iter().flat_map(|list| list.iter().copied());
    for id in ids.into_iter().flatten().chain(feature_ids) {
        if let Some(key) = host.block_key(id) {
            keys.insert(id.to_owned(), key);
        }
    }
    for id in spec.features.iter().filter_map(|f| match f {
        Feature::Tendrils { filler: Some(b) } => Some(b.id.as_str()),
        _ => None,
    }) {
        if let Some(key) = host.block_key(id) {
            keys.insert(id.to_owned(), key);
        }
    }
}

pub fn key(id: &str) -> Option<BlockKey> {
    KEYS.read().ok()?.get(id).copied()
}

fn id_or<'a>(block: &'a Option<BlockRef>, default: &'a str) -> &'a str {
    block.as_ref().map_or(default, |b| b.id.as_str())
}

pub fn ground(spec: &AgeSpec) -> i32 {
    let level = spec.ground_level.unwrap_or(64.0);
    level.clamp(36.0, 96.0).round() as i32
}

pub fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn seed(world: i64, age: i64) -> u64 {
    mix(mix(world as u64) ^ age as u64)
}

pub fn chunk_state(world: i64, age: i64, x: i32, z: i32) -> u64 {
    mix(seed(world, age) ^ (u64::from(x as u32) << 32) ^ u64::from(z as u32))
}

pub fn roll(state: &mut u64, n: u32) -> u32 {
    *state = mix(state.wrapping_add(0x9E37_79B9_7F4A_7C15));
    if n == 0 {
        0
    } else {
        ((*state >> 32) % u64::from(n)) as u32
    }
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn lattice(seed: u64, x: i64, z: i64) -> f64 {
    let h = mix(seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (z as u64)
            .rotate_left(32)
            .wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn value(seed: u64, x: f64, z: f64) -> f64 {
    let (x0, z0) = (x.floor(), z.floor());
    let (tx, tz) = (smooth(x - x0), smooth(z - z0));
    let (ix, iz) = (x0 as i64, z0 as i64);
    let c = |dx: i64, dz: i64| lattice(seed, ix + dx, iz + dz);
    let top = c(0, 0) + (c(1, 0) - c(0, 0)) * tx;
    let bottom = c(0, 1) + (c(1, 1) - c(0, 1)) * tx;
    (top + (bottom - top) * tz) * 2.0 - 1.0
}

fn fbm(seed: u64, x: i32, z: i32, scale: f64) -> f64 {
    let (fx, fz) = (f64::from(x) / scale, f64::from(z) / scale);
    0.7 * value(seed, fx, fz) + 0.3 * value(seed ^ 0x5151, fx * 2.0, fz * 2.0)
}

#[derive(Clone, Copy)]
struct Shape {
    floor: i32,
    ceiling: Option<i32>,
}

impl Shape {
    fn solid(self, y: i32) -> bool {
        y <= self.floor || self.ceiling.is_some_and(|c| y >= c)
    }
}

fn shape(kind: Terrain, seed: u64, x: i32, z: i32, ground: i32) -> Shape {
    match kind {
        Terrain::Flat => Shape {
            floor: ground - 1,
            ceiling: None,
        },
        Terrain::Nether => Shape {
            floor: 6 + (4.0 * fbm(seed, x, z, 48.0)).round() as i32,
            ceiling: Some(120 + (4.0 * fbm(seed ^ 1, x, z, 48.0)).round() as i32),
        },
        Terrain::End => {
            let dist = f64::from(x.div_euclid(16)).hypot(f64::from(z.div_euclid(16)));
            let base = (100.0 - 8.0 * dist).clamp(-100.0, 80.0);
            Shape {
                floor: (base + 4.0 * fbm(seed, x, z, 64.0)).round() as i32,
                ceiling: None,
            }
        }
        _ => Shape {
            floor: ground
                + (24.0 * fbm(seed, x, z, 128.0) + 6.0 * fbm(seed ^ 7, x, z, 24.0)).round() as i32,
            ceiling: None,
        },
    }
}

fn put(chunk: &mut dyn ChunkAccess, block: Option<BlockKey>, pos: [i32; 3]) {
    if let Some(block) = block {
        let state = chunk.state(block);
        chunk.set_block(pos, state);
    }
}

pub fn clear(chunk: &mut dyn ChunkAccess, pos: [i32; 3]) {
    put(chunk, key(AIR), pos);
}

pub fn hollow(chunk: &mut dyn ChunkAccess, pos: [i32; 3]) {
    let id = if pos[1] < LAVA_BELOW {
        "minecraft:lava"
    } else {
        AIR
    };
    put(chunk, key(id), pos);
}

pub fn column_floor(spec: &AgeSpec, world: i64, x: i32, z: i32) -> i32 {
    shape(spec.terrain, seed(world, spec.seed), x, z, ground(spec)).floor
}

fn snowy(biome: &str) -> bool {
    ["snowy", "ice", "frozen"].iter().any(|w| biome.contains(w))
}

fn cover(biome: &str, wet: bool) -> (&'static str, &'static str) {
    if biome.contains("desert") || biome.contains("beach") {
        ("minecraft:sand", "minecraft:sandstone")
    } else if biome.contains("badlands") {
        ("minecraft:red_sand", "minecraft:terracotta")
    } else if biome.contains("mushroom") {
        ("minecraft:mycelium", "minecraft:dirt")
    } else if wet && biome.contains("ocean") {
        ("minecraft:gravel", "minecraft:gravel")
    } else if wet && biome.contains("river") {
        ("minecraft:sand", "minecraft:sand")
    } else if biome.contains("stony") {
        ("minecraft:stone", "minecraft:stone")
    } else if wet {
        ("minecraft:dirt", "minecraft:dirt")
    } else if biome.contains("old_growth") && biome.contains("taiga") {
        ("minecraft:podzol", "minecraft:dirt")
    } else {
        ("minecraft:grass_block", "minecraft:dirt")
    }
}

fn surface(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, noise_seed: u64, ground: i32) {
    let pos = chunk.pos();
    let biomes: [String; 16] = std::array::from_fn(|i| {
        let at = [
            pos.x * 16 + (i / 4) as i32 * 4,
            ground,
            pos.z * 16 + (i % 4) as i32 * 4,
        ];
        chunk.biome_at(at).unwrap_or_default()
    });
    for dx in 0..16 {
        for dz in 0..16 {
            let (wx, wz) = (pos.x * 16 + dx, pos.z * 16 + dz);
            let floor = shape(spec.terrain, noise_seed, wx, wz, ground).floor;
            let biome = biomes[((dx / 4) * 4 + dz / 4) as usize].as_str();
            let wet = floor < spec.sea;
            let (top, filler) = cover(biome, wet);
            put(chunk, key(top), [wx, floor, wz]);
            for y in floor - SURFACE_DEPTH..floor {
                put(chunk, key(filler), [wx, y, wz]);
            }
            if snowy(biome) && !wet {
                put(chunk, key("minecraft:snow"), [wx, floor + 1, wz]);
            }
        }
    }
}

fn default_fill(kind: Terrain) -> &'static str {
    match kind {
        Terrain::Nether => NETHER_FILL,
        Terrain::End => END_FILL,
        _ => DEFAULT_FILL,
    }
}

pub fn build(spec: &AgeSpec, chunk: &mut dyn ChunkAccess) {
    let kind = spec.terrain;
    if kind == Terrain::Void {
        return;
    }
    let fallback = default_fill(kind);
    let fill = key(id_or(&spec.fill_block, fallback)).or_else(|| key(fallback));
    let sea_id = match (&spec.sea_block, kind) {
        (Some(block), _) => block.id.as_str(),
        (None, Terrain::End) => AIR,
        (None, _) => DEFAULT_SEA,
    };
    let sea = key(sea_id);
    let bedrock = match kind {
        Terrain::End => None,
        _ => key(BEDROCK),
    };
    let noise_seed = seed(chunk.seed(), spec.seed);
    let base = chunk.min_y();
    let top = base + chunk.height();
    let ground = ground(spec);
    let pos = chunk.pos();
    let flat = kind == Terrain::Flat;
    let mut layers = chunk_state(chunk.seed(), spec.seed ^ BEDROCK_SALT, pos.x, pos.z);
    for dx in 0..16 {
        for dz in 0..16 {
            let (wx, wz) = (pos.x * 16 + dx, pos.z * 16 + dz);
            let column = shape(kind, noise_seed, wx, wz, ground);
            let depth = if flat {
                1
            } else if bedrock.is_some() {
                roll(&mut layers, 5) as i32
            } else {
                0
            };
            let taper: [bool; 3] = std::array::from_fn(|k| {
                !flat && bedrock.is_some() && roll(&mut layers, 4) > k as u32
            });
            for y in base..top {
                let rel = y - base - depth;
                let tapered = (0..3).contains(&rel) && taper[rel as usize];
                let block = if rel < 0 || tapered {
                    bedrock
                } else if column.solid(y) {
                    fill
                } else if y <= spec.sea {
                    sea
                } else {
                    None
                };
                put(chunk, block, [wx, y, wz]);
            }
        }
    }
    let plain_fill = spec
        .fill_block
        .as_ref()
        .is_none_or(|b| b.id == DEFAULT_FILL);
    if plain_fill && matches!(kind, Terrain::Vanilla | Terrain::Normal | Terrain::Flat) {
        surface(spec, chunk, noise_seed, ground);
    }
}

fn qualify(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

fn pick(names: &[String], index: u64) -> Cow<'static, str> {
    Cow::Owned(names[(index % names.len() as u64) as usize].clone())
}

const DEFAULT_BIOME: &str = "minecraft:plains";

pub fn biomes(spec: &AgeSpec, chunk: &mut dyn ChunkBiomes) {
    let names: Vec<String> = spec.biomes.iter().map(|b| qualify(b)).collect();
    if names.is_empty() || matches!(spec.layout, Layout::Vanilla) {
        chunk.fill_biomes_from_noise(&mut |_| pick(&[DEFAULT_BIOME.to_owned()], 0));
        return;
    }
    let noise_seed = seed(chunk.seed(), spec.seed);
    match spec.layout {
        Layout::Vanilla => {}
        Layout::Single => chunk.fill_biomes_from_noise(&mut |_| pick(&names, 0)),
        Layout::Checkers => chunk.fill_biomes_from_noise(&mut |q| {
            let parity = (q[0] * 4).div_euclid(16) + (q[2] * 4).div_euclid(16);
            pick(&names, parity.rem_euclid(2) as u64)
        }),
        Layout::Zoom(zoom) => {
            let shift = 4 + u32::from(zoom.min(8));
            chunk.fill_biomes_from_noise(&mut |q| {
                let cell_x = (q[0] * 4) >> shift;
                let cell_z = (q[2] * 4) >> shift;
                pick(
                    &names,
                    mix(noise_seed ^ mix(cell_x as u64) ^ (cell_z as u64).rotate_left(21)),
                )
            })
        }
    }
}
