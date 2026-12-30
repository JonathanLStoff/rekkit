use mod_api::feature::RandomSource;
use mod_api::*;
use std::f64::consts::PI;
use std::sync::{LazyLock, OnceLock, PoisonError, RwLock};
use tc::infused_stone::Kind;
use tc::worldgen::biomes::{BiomeInfo, biome_info, known_biomes};

const STONES: [Kind; 5] = [Kind::Air, Kind::Fire, Kind::Water, Kind::Earth, Kind::Vis];

const BIOME_ODDS: i32 = 3;

const SIZE: i32 = 4;
const REPLACEABLE: &str = "minecraft:stone_ore_replaceables";

static REPLACEABLE_KEY: OnceLock<TagKey> = OnceLock::new();

static BIOMES: LazyLock<Vec<(String, u8)>> = LazyLock::new(|| {
    known_biomes()
        .map(|name| (format!("minecraft:{name}"), biome_info(name).element()))
        .filter(|(_, element)| *element != BiomeInfo::DEFAULT.element())
        .collect()
});

static KEYS: RwLock<Vec<(BiomeKey, u8)>> = RwLock::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let blocks = STONES.map(|kind| r.block_key(kind.block()));
    r.register_feature_type("infused_stone", Vec::new(), Vein(blocks));
}

pub fn data_changed(host: &dyn Host) {
    let tag = Identifier::parse(REPLACEABLE).ok();
    if let Some(key) = tag.and_then(|tag| host.tags().key(&tag)) {
        REPLACEABLE_KEY.get_or_init(|| key);
    }
}

pub fn tick(host: &dyn Host) {
    let first = BIOMES.first().and_then(|(id, _)| host.biome_key(id));
    let listed = KEYS.read().unwrap_or_else(PoisonError::into_inner);
    if first.is_none() || listed.first().map(|(key, _)| *key) == first {
        return;
    }
    drop(listed);
    *KEYS.write().unwrap_or_else(PoisonError::into_inner) = BIOMES
        .iter()
        .filter_map(|(id, element)| Some((host.biome_key(id)?, *element)))
        .collect();
}

fn biome_element(world: &mut dyn FeatureContext, pos: [i32; 3]) -> u8 {
    let quart = pos.map(|c| c >> 2);
    for (id, element) in BIOMES.iter() {
        match world.noise_biome_is(quart, id) {
            Some(true) => return *element,
            Some(false) => {}

            None => return live_element(world.biome(pos)),
        }
    }
    BiomeInfo::DEFAULT.element()
}

fn live_element(biome: Option<BiomeKey>) -> u8 {
    KEYS.read()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|(key, _)| Some(*key) == biome)
        .map_or(BiomeInfo::DEFAULT.element(), |(_, element)| *element)
}

fn pick(even: i32, odds: i32, biome: impl FnOnce() -> u8) -> usize {
    let element = if odds == 0 {
        usize::from(biome())
    } else {
        usize::try_from(even).unwrap_or(0) + 1
    };
    element.clamp(1, STONES.len()) - 1
}

fn cells(random: &mut dyn RandomSource, [x, y, z]: [i32; 3]) -> Vec<[i32; 3]> {
    let size = f64::from(SIZE);
    let angle = f64::from(random.next_float()) * PI;
    let (dx, dz) = (angle.sin() * size / 8.0, angle.cos() * size / 8.0);
    let from_y = f64::from(y + random.next_int_bound(3) - 2);
    let to_y = f64::from(y + random.next_int_bound(3) - 2);
    let mut cells = Vec::new();
    for step in 0..=SIZE {
        let along = f64::from(step) / size;
        let middle = [
            f64::from(x) + dx * (1.0 - 2.0 * along),
            from_y + (to_y - from_y) * along,
            f64::from(z) + dz * (1.0 - 2.0 * along),
        ];
        let width = random.next_double() * size / 16.0;
        let radius = (((along * PI).sin() + 1.0) * width + 1.0) / 2.0;
        let low = middle.map(|c| (c - radius).floor() as i32);
        let high = middle.map(|c| (c + radius).floor() as i32);

        let off =
            |block: i32, axis: usize| ((f64::from(block) + 0.5 - middle[axis]) / radius).powi(2);
        for bx in low[0]..=high[0] {
            for by in low[1]..=high[1] {
                for bz in low[2]..=high[2] {
                    let cell = [bx, by, bz];
                    if off(bx, 0) + off(by, 1) + off(bz, 2) < 1.0 && !cells.contains(&cell) {
                        cells.push(cell);
                    }
                }
            }
        }
    }
    cells
}

struct Vein([BlockKey; 5]);

impl FeatureType for Vein {
    fn place(
        &self,
        world: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let Some(&replaceable) = REPLACEABLE_KEY.get() else {
            return Ok(false);
        };
        let even = world.random().next_int_bound(5);
        let odds = world.random().next_int_bound(BIOME_ODDS);
        let stone = pick(even, odds, || biome_element(world, origin));
        let state = world.state(self.0[stone]);
        let mut placed = false;
        for cell in cells(world.random(), origin) {
            if world.ensure_can_write(cell) && world.block_in_tag(cell, replaceable) == Some(true) {
                placed |= world.set_block(cell, state, BlockUpdateFlags::CLIENTS);
            }
        }
        Ok(placed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::serde_json::Value;
    use rekkit_core::util::XorShift64;

    struct Dice(XorShift64);

    impl RandomSource for Dice {
        fn next_int(&mut self) -> i32 {
            self.0.next_u64() as i32
        }
        fn next_int_bound(&mut self, bound: i32) -> i32 {
            (self.0.next_u64() >> 33) as i32 % bound.max(1)
        }
        fn next_long(&mut self) -> i64 {
            self.0.next_u64() as i64
        }
        fn next_boolean(&mut self) -> bool {
            self.next_int_bound(2) == 1
        }
        fn next_float(&mut self) -> f32 {
            self.next_int_bound(1 << 24) as f32 / (1 << 24) as f32
        }
        fn next_double(&mut self) -> f64 {
            f64::from(self.next_int_bound(1 << 30)) / f64::from(1 << 30)
        }
        fn next_gaussian(&mut self) -> f64 {
            0.0
        }
    }

    fn json(text: &str) -> Value {
        ::serde_json::from_str(text).unwrap()
    }

    #[test]
    fn a_third_of_the_veins_and_a_fifth_of_the_rest_are_the_biomes() {
        for (biome, stone) in [
            ("minecraft:plains", Kind::Air),
            ("minecraft:desert", Kind::Fire),
            ("minecraft:swamp", Kind::Water),
            ("minecraft:forest", Kind::Earth),
            ("minecraft:nether_wastes", Kind::Vis),
            ("othermod:meadow", Kind::Air),
        ] {
            let mut counts = [0; 5];
            for even in 0..5 {
                for odds in 0..BIOME_ODDS {
                    counts[pick(even, odds, || biome_info(biome).element())] += 1;
                }
            }
            for (kind, count) in STONES.into_iter().zip(counts) {
                assert_eq!(count, if kind == stone { 7 } else { 2 }, "{biome} {kind:?}");
            }
        }
    }

    #[test]
    fn every_known_biome_is_listed_unless_it_is_air() {
        for name in known_biomes() {
            let id = format!("minecraft:{name}");
            let listed: Vec<u8> = BIOMES
                .iter()
                .filter(|(other, _)| *other == id)
                .map(|(_, element)| *element)
                .collect();
            match biome_info(name).element() {
                1 => assert!(listed.is_empty(), "{id}"),
                element => assert_eq!(listed, [element], "{id}"),
            }
        }
        assert!(BIOMES.iter().any(|(id, _)| id == "minecraft:desert"));
    }

    #[test]
    fn veins_are_small_and_stay_between_y_minus_3_and_59() {
        let mut dice = Dice(XorShift64::new(7));
        let (mut lowest, mut highest, mut blocks) = (i32::MAX, i32::MIN, 0);
        for round in 0..60_000 {
            let vein = cells(&mut dice, [-5, round % 60, 9]);
            for [x, y, z] in &vein {
                assert!((x + 5).abs() <= 2 && (z - 9).abs() <= 2, "{vein:?}");
                lowest = lowest.min(*y);
                highest = highest.max(*y);
            }
            blocks += vein.len();
        }
        assert!(lowest >= -3 && highest <= 59, "{lowest} to {highest}");

        let mean = blocks as f64 / 60_000.0;
        assert!((1.2..5.5).contains(&mean), "{mean}");
    }

    #[test]
    fn a_new_overworld_chunk_gets_eight_veins_at_y_0_to_59() {
        let feature = json(include_str!(
            "../../../../content/data/thaumrust_3/worldgen/feature/ore_infused_stone.json"
        ));
        assert_eq!(feature["type"], "thaumrust_3:infused_stone");
        let placed = json(include_str!(
            "../../../../content/data/thaumrust_3/worldgen/placed_feature/ore_infused_stone.json"
        ));
        assert_eq!(placed["feature"], "thaumrust_3:ore_infused_stone");
        let steps = placed["placement"].as_array().unwrap();
        let step = |kind: &str| steps.iter().find(|step| step["type"] == kind).unwrap();
        assert!(
            steps
                .iter()
                .any(|step| step["type"] == "thaumrust_3:not_flat")
        );
        assert_eq!(step("minecraft:count")["count"], 8);
        let height = &step("minecraft:height_range")["height"];
        assert_eq!(height["min_inclusive"]["absolute"], 0);
        assert_eq!(height["max_inclusive"]["absolute"], 59);

        let added = json(include_str!(
            "../../../../content/data/thaumrust_3/neoforge/biome_modifier/ore_infused_stone.json"
        ));
        assert_eq!(added["biomes"], "#minecraft:is_overworld");
        assert_eq!(added["features"][0], "thaumrust_3:ore_infused_stone");
    }
}
