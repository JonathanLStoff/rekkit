//! Placing the ores and the hellfish in the Nether (`NetherOresWorldGenHandler#generateNether`).
//!
//! The veins are the original's own shape, not `minecraft:ore`'s, which draws one ball fewer and
//! places nothing at size 2.

use std::f32::consts::{FRAC_PI_2, PI};

use mod_api::feature::RandomSource;
use mod_api::{
    BlockKey, BlockUpdateFlags, FeatureContext, FeatureError, FeatureType, Registrar,
    RegistrationContext, strict_math,
};

use crate::settings;

/// An ore's veins (`Ores`: its groups per chunk and blocks per group).
struct Ore {
    name: &'static str,
    veins: u32,
    size: u32,
    material: Material,
}

/// Where an ore's material comes from: without it, the ore does not generate.
enum Material {
    Vanilla,
    /// Any one of these mods.
    Mods(&'static [&'static str]),
}

use Material::{Mods, Vanilla};

/// No ported mod has the material.
const NONE: Material = Mods(&[]);
const TE: &str = "thermal_expansion";
const IC2: &str = "inrustrialcraft_2";
const RP2: &str = "rustpower_2";
const RC: &str = "railcraft";

const fn ore(name: &'static str, veins: u32, size: u32, material: Material) -> Ore {
    Ore {
        name,
        veins,
        size,
        material,
    }
}

/// In the original's order, which is the order they are placed in.
const ORES: [Ore; 32] = [
    ore("coal", 8, 16, Vanilla),
    ore("diamond", 4, 3, Vanilla),
    ore("gold", 8, 6, Vanilla),
    ore("iron", 8, 8, Vanilla),
    ore("lapis", 6, 6, Vanilla),
    ore("redstone", 6, 8, Vanilla),
    ore("copper", 8, 8, Vanilla),
    ore("tin", 8, 8, Mods(&[TE, IC2, RP2])),
    ore("emerald", 3, 2, Vanilla),
    ore("silver", 6, 4, Mods(&[TE, IC2, RP2])),
    ore("lead", 6, 6, Mods(&[TE])),
    ore("uranium", 3, 2, Mods(&[IC2])),
    ore("nikolite", 8, 4, Mods(&[RP2])),
    ore("ruby", 6, 3, Mods(&[RP2])),
    ore("peridot", 6, 3, Mods(&[RP2])),
    ore("sapphire", 6, 3, Mods(&[RP2])),
    ore("platinum", 1, 3, Mods(&[TE])),
    ore("nickel", 4, 6, Mods(&[TE])),
    ore("steel", 3, 4, Mods(&[RC])),
    ore("iridium", 1, 2, Mods(&[IC2])),
    ore("osmium", 8, 7, NONE),
    ore("sulfur", 12, 12, Mods(&[RC, TE])),
    ore("titanium", 3, 2, NONE),
    ore("mithril", 6, 6, Mods(&[TE])),
    ore("adamantium", 5, 4, NONE),
    ore("rutile", 3, 4, NONE),
    ore("tungsten", 8, 8, Mods(&[RP2])),
    ore("amber", 5, 6, NONE),
    ore("tennantite", 8, 8, NONE),
    ore("salt", 5, 5, NONE),
    ore("saltpeter", 6, 4, Mods(&[RC, TE])),
    ore("magnesium", 4, 5, NONE),
];

impl Ore {
    fn block(&self) -> String {
        format!("{}:nether_{}_ore", nether::MOD_ID, self.name)
    }

    fn generates(&self, installed: impl Fn(&str) -> bool) -> bool {
        match self.material {
            Vanilla => true,
            Mods(mods) => mods.iter().any(|id| installed(id)),
        }
    }
}

/// Where a vein of the chunk whose lowest corner is `x`, `z` starts.
fn vein_start(random: &mut dyn RandomSource, [x, z]: [i32; 2]) -> [i32; 3] {
    let heights = settings::VEIN_MAX_Y - settings::VEIN_MIN_Y + 1;
    [
        x + random.next_int_bound(16),
        settings::VEIN_MIN_Y + random.next_int_bound(heights),
        z + random.next_int_bound(16),
    ]
}

fn sin(angle: f32) -> f64 {
    strict_math::sin(f64::from(angle))
}

/// The positions of one vein, each once (`WorldGenNetherOres#func_76484_a`): balls along a
/// sloping line through `start`, thickest in the middle. Without the original's shift of 8,
/// which today's chunk corner already has.
fn vein(random: &mut dyn RandomSource, [x, y, z]: [i32; 3], mut size: u32) -> Vec<[i32; 3]> {
    let angle = random.next_float() * PI;
    let y_from = f64::from(y + random.next_int_bound(3) - 2);
    let y_to = f64::from(y + random.next_int_bound(3) - 2);
    if size == 1 && y_from > y_to {
        size += 1;
    }
    if size == 2 && angle > FRAC_PI_2 {
        size += 1;
    }
    let length = f64::from(size);
    let reach_x = sin(angle) * length / 8.0;
    let reach_z = strict_math::cos(f64::from(angle)) * length / 8.0;

    let mut found = Vec::new();
    // One ball more than the size.
    for ball in 0..=size {
        let along = f64::from(ball) / length;
        let center = [
            f64::from(x) + reach_x * (1.0 - 2.0 * along),
            y_from + (y_to - y_from) * along,
            f64::from(z) + reach_z * (1.0 - 2.0 * along),
        ];
        let thickness = random.next_double() * length / 16.0;
        let radius = ((sin(ball as f32 * PI / size as f32) + 1.0) * thickness + 1.0) / 2.0;
        let range = |axis: usize| {
            let low = (center[axis] - radius).floor() as i32;
            let high = (center[axis] + radius).floor() as i32;
            low..=high
        };
        // How far a block's middle is from the ball's, squared, in radii.
        let off = |axis: usize, at: i32| ((f64::from(at) + 0.5 - center[axis]) / radius).powi(2);
        for bx in range(0) {
            for by in range(1) {
                for bz in range(2) {
                    if off(0, bx) + off(1, by) + off(2, bz) < 1.0 {
                        found.push([bx, by, bz]);
                    }
                }
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// One block's veins in each chunk.
struct Veins {
    block: BlockKey,
    count: u32,
    size: u32,
}

/// A feature that places all its veins in the chunk of its origin, at any height.
struct ChunkVeins {
    veins: Vec<Veins>,
    /// What the veins may replace (`BlockHellfish#isReplaceableOreGen`).
    replaces: [BlockKey; 2],
}

impl FeatureType for ChunkVeins {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        [x, _, z]: [i32; 3],
    ) -> Result<bool, FeatureError> {
        for veins in &self.veins {
            let state = context.state(veins.block);
            for _ in 0..veins.count {
                let start = vein_start(context.random(), [x, z]);
                for pos in vein(context.random(), start, veins.size) {
                    // Asked first: a read outside the region would end the feature.
                    if context.ensure_can_write(pos)
                        && context
                            .block(pos)
                            .is_some_and(|old| self.replaces.contains(&old.block()))
                    {
                        context.set_block(pos, state, BlockUpdateFlags::CLIENTS);
                    }
                }
            }
        }
        // The original answers true whatever it placed.
        Ok(true)
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let hellfish = r.block_key("rusty_nether_ores:hellfish_netherrack");
    let replaces = [r.block_key("minecraft:netherrack"), hellfish];
    let ores = ORES
        .iter()
        .filter(|ore| ore.generates(settings::installed))
        .map(|ore| Veins {
            block: r.block_key(&ore.block()),
            count: ore.veins,
            size: ore.size,
        })
        .collect();
    let hellfish = vec![Veins {
        block: hellfish,
        count: settings::HELLFISH_VEINS,
        size: settings::HELLFISH_VEIN_SIZE,
    }];
    for (name, veins) in [("ore_veins", ores), ("hellfish_veins", hellfish)] {
        r.register_feature_type(name, Vec::new(), ChunkVeins { veins, replaces });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{LegacyRandom, RandomSource as GameRandom};
    use serde_json::{Value, json};

    struct Seeded(LegacyRandom);

    fn seeded(seed: i64) -> Seeded {
        Seeded(LegacyRandom::new(seed))
    }

    impl RandomSource for Seeded {
        fn next_int(&mut self) -> i32 {
            GameRandom::next_int(&mut self.0)
        }
        fn next_int_bound(&mut self, bound: i32) -> i32 {
            GameRandom::next_int_bound(&mut self.0, bound).unwrap_or(0)
        }
        fn next_long(&mut self) -> i64 {
            GameRandom::next_long(&mut self.0)
        }
        fn next_boolean(&mut self) -> bool {
            GameRandom::next_boolean(&mut self.0)
        }
        fn next_float(&mut self) -> f32 {
            GameRandom::next_float(&mut self.0)
        }
        fn next_double(&mut self) -> f64 {
            GameRandom::next_double(&mut self.0)
        }
        fn next_gaussian(&mut self) -> f64 {
            GameRandom::next_gaussian(&mut self.0)
        }
    }

    /// Draws the same float and double each time, and the highest of each int.
    struct Fixed {
        float: f32,
        double: f64,
    }

    impl RandomSource for Fixed {
        fn next_int(&mut self) -> i32 {
            i32::MAX
        }
        fn next_int_bound(&mut self, bound: i32) -> i32 {
            bound - 1
        }
        fn next_long(&mut self) -> i64 {
            i64::MAX
        }
        fn next_boolean(&mut self) -> bool {
            true
        }
        fn next_float(&mut self) -> f32 {
            self.float
        }
        fn next_double(&mut self) -> f64 {
            self.double
        }
        fn next_gaussian(&mut self) -> f64 {
            0.0
        }
    }

    const MOST: f64 = 0.999_999;

    /// The spec's 'Vein shape' table, from a simulation of the original.
    #[test]
    fn blocks_per_vein_match_the_original() {
        let table = [
            (2, 0.23),
            (3, 0.46),
            (4, 2.41),
            (5, 3.63),
            (6, 4.41),
            (8, 5.80),
            (12, 11.96),
            (16, 20.08),
        ];
        for (size, expected) in table {
            let mut random = seeded(1);
            let rounds = 120_000 / size;
            let blocks: usize = (0..rounds)
                .map(|_| vein(&mut random, [0, 64, 0], size).len())
                .sum();
            let average = blocks as f64 / f64::from(rounds);
            assert!(
                (average / expected - 1.0).abs() < 0.05,
                "size {size}: {average}, not {expected}"
            );
        }
    }

    #[test]
    fn a_level_vein_is_the_cube_the_formula_gives() {
        // Along z, its thickest ball 2 across: the 8 blocks that meet at the start.
        let mut random = Fixed {
            float: 0.0,
            double: MOST,
        };
        let mut cube = Vec::new();
        for x in [9, 10] {
            for y in [63, 64] {
                for z in [-21, -20] {
                    cube.push([x, y, z]);
                }
            }
        }
        assert_eq!(vein(&mut random, [10, 64, -20], 8), cube);
        // At its thinnest no ball reaches the middle of a block.
        random.double = 0.0;
        assert_eq!(vein(&mut random, [10, 64, -20], 8), Vec::<[i32; 3]>::new());
    }

    #[test]
    fn a_vein_of_2_places_blocks_only_when_it_grows_to_3() {
        let mut grown = 0;
        for seed in 0..20_000 {
            let small = vein(&mut seeded(seed), [0, 64, 0], 2);
            if seeded(seed).next_float() * PI > FRAC_PI_2 {
                assert_eq!(small, vein(&mut seeded(seed), [0, 64, 0], 3));
                grown += usize::from(!small.is_empty());
            } else {
                assert!(small.is_empty(), "seed {seed}: {small:?}");
            }
        }
        assert!(grown > 0);
    }

    #[test]
    fn a_seed_always_gives_the_same_vein_near_its_start() {
        for seed in 0..2_000 {
            let blocks = vein(&mut seeded(seed), [100, 64, -100], 16);
            assert_eq!(blocks, vein(&mut seeded(seed), [100, 64, -100], 16));
            for [x, y, z] in blocks {
                // Never past the ring of chunks a feature may write.
                assert!((x - 100).abs() <= 4 && (y - 64).abs() <= 4 && (z + 100).abs() <= 4);
            }
        }
    }

    #[test]
    fn veins_start_anywhere_in_the_chunk_from_y_1_to_126() {
        let mut random = seeded(7);
        let starts: Vec<_> = (0..20_000)
            .map(|_| vein_start(&mut random, [-32, 48]))
            .collect();
        let range = |axis: usize| {
            let values = starts.iter().map(|start| start[axis]);
            (values.clone().min().unwrap(), values.max().unwrap())
        };
        assert_eq!(
            [range(0), range(1), range(2)],
            [(-32, -17), (1, 126), (48, 63)]
        );
    }

    fn generating(mods: &[&str]) -> Vec<&'static str> {
        ORES.iter()
            .filter(|ore| ore.generates(|id| mods.contains(&id)))
            .map(|ore| ore.name)
            .collect()
    }

    #[test]
    fn ores_follow_the_installed_mods() {
        let vanilla = [
            "coal", "diamond", "gold", "iron", "lapis", "redstone", "copper", "emerald",
        ];
        assert_eq!(generating(&[]), vanilla);
        assert_eq!(generating(&["buildrust"]), vanilla);
        let added = |id: &str| {
            let mut ores = generating(&[id]);
            ores.retain(|name| !vanilla.contains(name));
            ores
        };
        assert_eq!(
            added(TE),
            [
                "tin",
                "silver",
                "lead",
                "platinum",
                "nickel",
                "sulfur",
                "mithril",
                "saltpeter"
            ]
        );
        assert_eq!(added(IC2), ["tin", "silver", "uranium", "iridium"]);
        assert_eq!(
            added(RP2),
            [
                "tin", "silver", "nikolite", "ruby", "peridot", "sapphire", "tungsten"
            ]
        );
        assert_eq!(added(RC), ["steel", "sulfur", "saltpeter"]);
        // The other 8 have no ported mod.
        assert_eq!(generating(&[TE, IC2, RP2, RC]).len(), 24);
    }

    #[test]
    fn every_ore_is_a_block_of_ours() {
        let tables = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../content/data/rusty_nether_ores/loot_table/blocks"
        );
        for ore in &ORES {
            let table = format!("{tables}/nether_{}_ore.json", ore.name);
            assert!(std::path::Path::new(&table).exists(), "{table}");
        }
    }

    #[test]
    fn the_data_adds_both_features_to_the_nether_only() {
        let read = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        macro_rules! data {
            ($path:literal) => {
                read(include_str!(concat!(
                    "../../content/data/rusty_nether_ores/",
                    $path
                )))
            };
        }
        let modifier = data!("neoforge/biome_modifier/nether_veins.json");
        assert_eq!(modifier["type"], "neoforge:add_features");
        assert_eq!(modifier["biomes"], "#minecraft:is_nether");
        let ids = [
            "rusty_nether_ores:ore_veins",
            "rusty_nether_ores:hellfish_veins",
        ];
        assert_eq!(modifier["features"], json!(ids));
        let features = [
            data!("worldgen/feature/ore_veins.json"),
            data!("worldgen/feature/hellfish_veins.json"),
        ];
        let placed = [
            data!("worldgen/placed_feature/ore_veins.json"),
            data!("worldgen/placed_feature/hellfish_veins.json"),
        ];
        for ((id, feature), placed) in ids.iter().zip(features).zip(placed) {
            assert_eq!(feature, json!({ "type": id }));
            assert_eq!(placed, json!({ "feature": id, "placement": [] }));
        }
    }
}
