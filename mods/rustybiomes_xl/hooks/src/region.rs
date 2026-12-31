use mod_api::{BiomePoint, BiomeRegion, Registrar};

fn band(biome: &str, temperature: (f32, f32), continentalness: (f32, f32)) -> BiomePoint {
    BiomePoint {
        biome: biome.into(),
        temperature,
        humidity: (-1.0, 1.0),
        continentalness,
        erosion: (-1.0, 1.0),
        depth: (0.0, 0.0),
        weirdness: (-1.0, 1.0),
        offset: 0.0,
    }
}

fn land(biome: &str, [temperature, humidity, erosion, weirdness]: [(f32, f32); 4]) -> BiomePoint {
    BiomePoint {
        biome: format!("rustybiomes_xl:{biome}"),
        temperature,
        humidity,
        continentalness: (-0.11, 1.0),
        erosion,
        depth: (0.0, 0.0),
        weirdness,
        offset: 0.02,
    }
}

fn river(biome: &str, temperature: (f32, f32)) -> BiomePoint {
    BiomePoint {
        erosion: (-0.375, 1.0),
        weirdness: (-0.05, 0.05),
        ..band(biome, temperature, (-0.11, 1.0))
    }
}

pub fn declare(registrar: &mut dyn Registrar) {
    let deep = (-1.2, -0.455);
    let shallow = (-0.455, -0.19);
    let coast = (-0.19, -0.11);
    let region = BiomeRegion {
        dimension: "minecraft:overworld".into(),
        weight: 10,
        points: vec![
            band("minecraft:deep_frozen_ocean", (-1.0, -0.45), deep),
            band("minecraft:deep_cold_ocean", (-0.45, -0.15), deep),
            band("minecraft:deep_ocean", (-0.15, 0.2), deep),
            band("minecraft:deep_lukewarm_ocean", (0.2, 1.0), deep),
            band("minecraft:frozen_ocean", (-1.0, -0.45), shallow),
            band("minecraft:cold_ocean", (-0.45, -0.15), shallow),
            band("minecraft:ocean", (-0.15, 0.2), shallow),
            band("minecraft:lukewarm_ocean", (0.2, 0.55), shallow),
            band("minecraft:warm_ocean", (0.55, 1.0), shallow),
            band("minecraft:snowy_beach", (-1.0, -0.15), coast),
            band("minecraft:beach", (-0.15, 1.0), coast),
            river("minecraft:frozen_river", (-1.0, -0.15)),
            river("minecraft:river", (-0.15, 1.0)),
            land(
                "alpine",
                [(-1.0, -0.45), (-1.0, 1.0), (-1.0, -0.2), (0.0, 1.0)],
            ),
            land(
                "mountain_taiga",
                [(-1.0, -0.45), (-1.0, 1.0), (-1.0, -0.2), (-1.0, 0.0)],
            ),
            land(
                "glacier",
                [(-1.0, -0.45), (-1.0, -0.19), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "ice_wasteland",
                [(-1.0, -0.45), (-0.19, 0.19), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "tundra",
                [(-1.0, -0.45), (0.19, 1.0), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "pine_forest",
                [(-0.45, -0.15), (-1.0, 1.0), (-1.0, -0.2), (-1.0, 0.0)],
            ),
            land(
                "snow_forest",
                [(-0.45, -0.15), (-1.0, 1.0), (-1.0, -0.2), (0.0, 1.0)],
            ),
            land(
                "shrubland",
                [(-0.45, -0.15), (-1.0, -0.3), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "meadow",
                [(-0.45, -0.15), (-0.3, 0.0), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "birch_forest",
                [(-0.45, -0.15), (0.0, 0.3), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "snowy_rainforest",
                [(-0.45, -0.15), (0.3, 1.0), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "forested_hills",
                [(-0.15, 0.2), (-1.0, 1.0), (-1.0, -0.2), (-1.0, 0.0)],
            ),
            land(
                "green_hills",
                [(-0.15, 0.2), (-1.0, 1.0), (-1.0, -0.2), (0.0, 1.0)],
            ),
            land(
                "marsh",
                [(-0.15, 0.2), (-1.0, 1.0), (0.35, 1.0), (-1.0, 0.0)],
            ),
            land(
                "green_swamplands",
                [(-0.15, 0.2), (-1.0, 1.0), (0.35, 1.0), (0.0, 1.0)],
            ),
            land(
                "woodlands",
                [(-0.15, 0.2), (-1.0, 0.0), (-0.2, 0.35), (-1.0, 0.0)],
            ),
            land(
                "forested_island",
                [(-0.15, 0.2), (-1.0, 0.0), (-0.2, 0.35), (0.0, 1.0)],
            ),
            land(
                "autumn_woods",
                [(-0.15, 0.2), (0.0, 1.0), (-0.2, 0.35), (-1.0, 0.0)],
            ),
            land(
                "temperate_rainforest",
                [(-0.15, 0.2), (0.0, 1.0), (-0.2, 0.35), (0.0, 1.0)],
            ),
            land(
                "redwood_forest",
                [(0.2, 0.55), (-1.0, 1.0), (-1.0, -0.2), (-1.0, 0.0)],
            ),
            land(
                "extreme_jungle",
                [(0.2, 0.55), (-1.0, 1.0), (-1.0, -0.2), (0.0, 1.0)],
            ),
            land(
                "lush_redwoods",
                [(0.2, 0.55), (-1.0, -0.19), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "rainforest",
                [(0.2, 0.55), (-0.19, 0.19), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "mini_jungle",
                [(0.2, 0.55), (0.19, 1.0), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "mountain_ridge",
                [(0.55, 1.0), (-1.0, 1.0), (-1.0, -0.2), (-1.0, 0.0)],
            ),
            land(
                "mountainous_desert",
                [(0.55, 1.0), (-1.0, 1.0), (-1.0, -0.2), (0.0, 1.0)],
            ),
            land(
                "savanna",
                [(0.55, 1.0), (-1.0, 0.0), (-0.2, 1.0), (-1.0, 1.0)],
            ),
            land(
                "wasteland",
                [(0.55, 1.0), (0.0, 1.0), (-0.2, 1.0), (-1.0, 1.0)],
            ),
        ],
    };
    let _ = registrar.declare_biome_region("biomes", region);
}
