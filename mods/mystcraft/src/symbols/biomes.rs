use crate::age::spec::Layout;
use crate::age::AgeBuilder;
use crate::instability::tuning::{BIOME_EXTRA_PENALTY, MISSING_BIOME, MISSING_CONTROLLER};
use crate::symbols::Symbol;

const MISSING_KINDS: [&str; 7] = [
    "biocon_single",
    "biocon_tiled",
    "biocon_tiny",
    "biocon_small",
    "biocon_medium",
    "biocon_large",
    "biocon_huge",
];

fn biome_bounds(id: &str) -> (usize, usize) {
    match id {
        "biocon_single" => (1, 1),
        "biocon_tiled" => (2, 2),
        _ => (3, 1000),
    }
}

pub fn fill_controller(b: &mut AgeBuilder) {
    if b.spec.symbols.iter().any(|id| id.starts_with("biocon_")) || b.biome_count() == 0 {
        return;
    }
    let id = MISSING_KINDS[b.below(MISSING_KINDS.len() as u32) as usize];
    b.add_instability(MISSING_CONTROLLER);
    let (min, max) = biome_bounds(id);
    let randoms: Vec<&Symbol> = SYMBOLS
        .iter()
        .filter(|s| s.id.starts_with("biome_") && s.rarity > 0.0)
        .collect();
    while b.biome_count() < min {
        let symbol = randoms[b.below(randoms.len() as u32) as usize];
        (symbol.apply)(b);
        b.add_instability(MISSING_BIOME);
    }
    let extra = b.biome_count().saturating_sub(max);
    if extra > 0 {
        b.add_instability(BIOME_EXTRA_PENALTY * extra as i32);
        b.keep_biomes(max);
    }
    if let Some(symbol) = crate::symbols::find(id) {
        (symbol.apply)(b);
    }
}

fn sized_layout(b: &mut AgeBuilder, zoom: u8) {
    b.spec.biomes = b.take_biomes();
    b.spec.layout = Layout::Zoom(zoom);
}

fn single(b: &mut AgeBuilder) {
    let mut biomes = b.take_biomes();
    biomes.truncate(1);
    b.spec.biomes = biomes;
    b.spec.layout = Layout::Single;
}

fn tiled(b: &mut AgeBuilder) {
    b.spec.biomes = b.take_biomes();
    b.spec.layout = Layout::Checkers;
}

fn native(b: &mut AgeBuilder) {
    b.spec.layout = Layout::Vanilla;
}

fn fold_height(b: &mut AgeBuilder, min: f32, max: f32) {
    let level = 64.0 + ((((min + max) * 128.0) as i32) >> 1) as f32;
    b.spec.ground_level = Some(match b.spec.ground_level {
        None => level,
        Some(old) => (old + level) / 2.0,
    });
}

macro_rules! biome {
    ($id:literal, $name:literal, $rarity:literal, $target:literal, $min:literal, $max:literal) => {
        Symbol {
            id: $id,
            rarity: $rarity,
            words: ["Nature", "Nurture", "Encourage", $name],
            instability: 0,
            apply: {
                fn apply(b: &mut AgeBuilder) {
                    b.push_biome($target);
                    fold_height(b, $min, $max);
                }
                apply
            },
        }
    };
}

macro_rules! controller {
    ($id:literal, $name:literal, $rarity:literal, $zoom:literal) => {
        Symbol {
            id: $id,
            rarity: $rarity,
            words: ["Constraint", "Nature", "Weave", $name],
            instability: 0,
            apply: {
                fn apply(b: &mut AgeBuilder) {
                    sized_layout(b, $zoom);
                }
                apply
            },
        }
    };
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "biocon_single",
        rarity: 0.93,
        words: ["Constraint", "Nature", "Infinite", "Static"],
        instability: 0,
        apply: single,
    },
    Symbol {
        id: "biocon_tiled",
        rarity: 0.78,
        words: ["Constraint", "Nature", "Chain", "Mutual"],
        instability: 0,
        apply: tiled,
    },
    Symbol {
        id: "biocon_native",
        rarity: 0.0,
        words: ["Constraint", "Nature", "Tradition", "Sustain"],
        instability: 0,
        apply: native,
    },
    controller!("biocon_tiny", "Tiny", 0.71, 0),
    controller!("biocon_small", "Small", 0.79, 1),
    controller!("biocon_medium", "Medium", 0.93, 2),
    controller!("biocon_large", "Large", 0.85, 3),
    controller!("biocon_huge", "Huge", 0.9, 4),
    biome!("biome_ocean", "Ocean", 0.96, "minecraft:ocean", -1.0, 0.4),
    biome!("biome_plains", "Plains", 0.96, "minecraft:plains", 0.1, 0.3),
    biome!("biome_desert", "Desert", 0.96, "minecraft:desert", 0.1, 0.2),
    biome!(
        "biome_extreme_hills",
        "Extreme Hills",
        0.96,
        "minecraft:windswept_hills",
        0.3,
        1.5
    ),
    biome!("biome_forest", "Forest", 0.96, "minecraft:forest", 0.1, 0.3),
    biome!("biome_taiga", "Taiga", 0.96, "minecraft:taiga", 0.1, 0.4),
    biome!(
        "biome_swampland",
        "Swampland",
        0.96,
        "minecraft:swamp",
        -0.2,
        0.1
    ),
    biome!("biome_river", "River", 0.96, "minecraft:river", -0.5, 0.0),
    biome!(
        "biome_hell",
        "Hell",
        0.96,
        "minecraft:nether_wastes",
        0.1,
        0.3
    ),
    biome!("biome_sky", "Sky", 0.0, "minecraft:the_end", 0.1, 0.3),
    biome!(
        "biome_frozen_ocean",
        "Frozen Ocean",
        0.96,
        "minecraft:frozen_ocean",
        -1.0,
        0.5
    ),
    biome!(
        "biome_frozen_river",
        "Frozen River",
        0.96,
        "minecraft:frozen_river",
        -0.5,
        0.0
    ),
    biome!(
        "biome_ice_plains",
        "Ice Plains",
        0.96,
        "minecraft:snowy_plains",
        0.1,
        0.3
    ),
    biome!(
        "biome_ice_mountains",
        "Ice Mountains",
        0.96,
        "minecraft:snowy_slopes",
        0.3,
        1.3
    ),
    biome!(
        "biome_mushroom_island",
        "Mushroom Island",
        0.96,
        "minecraft:mushroom_fields",
        0.2,
        1.0
    ),
    biome!(
        "biome_mushroom_island_shore",
        "Mushroom Island Shore",
        0.96,
        "minecraft:mushroom_fields",
        -1.0,
        0.1
    ),
    biome!("biome_beach", "Beach", 0.96, "minecraft:beach", 0.0, 0.1),
    biome!(
        "biome_desert_hills",
        "Desert Hills",
        0.96,
        "minecraft:desert",
        0.3,
        0.8
    ),
    biome!(
        "biome_forest_hills",
        "Forest Hills",
        0.96,
        "minecraft:forest",
        0.3,
        0.7
    ),
    biome!(
        "biome_taiga_hills",
        "Taiga Hills",
        0.96,
        "minecraft:taiga",
        0.3,
        0.8
    ),
    biome!(
        "biome_extreme_hills_edge",
        "Extreme Hills Edge",
        0.96,
        "minecraft:windswept_hills",
        0.2,
        0.8
    ),
    biome!("biome_jungle", "Jungle", 0.96, "minecraft:jungle", 0.2, 0.4),
    biome!(
        "biome_jungle_hills",
        "Jungle Hills",
        0.96,
        "minecraft:jungle",
        1.8,
        0.5
    ),
];
