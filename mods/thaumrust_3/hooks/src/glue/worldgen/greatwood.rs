//! The greatwoods of new chunks (`ThaumcraftWorldGenerator#generateGreatwood`, `WorldGenGreatwoodTrees`).
//!
//! The feature `greatwood_tree` grows one tree wherever it is placed, one in eight with spiders. What decides
//! whether a chunk gets one stands before it in the placed feature: the placement `greatwood_chunk` rolls and
//! leaves out flat worlds, and the biomes are those of the biome modifier.

use std::cell::RefCell;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::magical_trees::{GREATWOOD_LEAVES, GREATWOOD_LOG, SILVERWOOD_LEAVES, SILVERWOOD_LOG};
use tc::worldgen::tree_shape::{ChunkTree, Here, LogAxis, chunk_tree, generate_greatwood};

use super::filling;
use super::waiting::{self, Waiting};

const SPIDER: &str = "minecraft:cave_spider";
const LOOT: &str = "minecraft:chests/simple_dungeon";

/// A biome with trees: the roll is made before the place is known, and the biome filter after it does the rest.
const WOODED: &str = "minecraft:plains";

/// The open levels with a superflat generator.
static FLAT: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The spiders' spawners still to be filled, each with its chest below. A feature cannot fill a block entity, so
/// the level's tick does.
static PLACED: Mutex<Waiting> = Mutex::new(Waiting::new());

/// The spawner and the chest.
static NEST: OnceLock<[BlockKey; 2]> = OnceLock::new();

/// Those of a level, saved with it: a chunk may be made long before it is loaded.
static NESTS: AttachmentType<Vec<[i32; 3]>> = AttachmentType {
    namespace: "thaumrust_3",
    name: "spider_nests",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |nests| {
            let numbers = nests.iter().flatten().copied().collect();
            Ok([("nests".into(), Tag::IntArray(numbers))].into())
        },
        decode: |saved| match saved.get(&"nests".into()) {
            Some(Tag::IntArray(numbers)) => Ok(numbers.as_chunks().0.to_vec()),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub fn register(r: &mut dyn Registrar) {
    let blocks = Blocks {
        log: r.block_key(GREATWOOD_LOG),
        leaves: r.block_key(GREATWOOD_LEAVES),
        other_log: r.block_key(SILVERWOOD_LOG),
        other_leaves: r.block_key(SILVERWOOD_LEAVES),
        soil: ["minecraft:grass_block", "minecraft:dirt"].map(|id| r.block_key(id)),
        spawner: r.block_key("minecraft:spawner"),
        chest: r.block_key("minecraft:chest"),
        web: r.block_key("minecraft:cobweb"),
    };
    let _ = NEST.set([blocks.spawner, blocks.chest]);
    r.register_feature_type("greatwood", Vec::new(), Greatwood(blocks));
    // The two share one roll, so that no chunk has both.
    for (name, tree) in [
        ("greatwood_chunk", ChunkTree::Greatwood),
        ("silverwood_chunk", ChunkTree::Silverwood),
    ] {
        r.register_placement_modifier_type(name, Vec::new(), Chance(tree));
    }
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `level_load`, before the level's first chunk.
pub fn level_opened(host: &dyn Host, dimension: &str) {
    waiting::lock(&PLACED).level_opened(dimension);
    let generator = host
        .level(dimension)
        .and_then(|level| level.generator_type(host));
    let mut flat = lock(&FLAT);
    flat.retain(|open| open != dimension);
    if generator.is_some_and(|id| id.to_string() == FLAT_GENERATOR) {
        flat.push(dimension.to_string());
    }
}

/// Whether an open level is flat, for world generation, which has no host to ask.
pub fn is_flat(dimension: Option<&str>) -> bool {
    dimension.is_some_and(|dimension| lock(&FLAT).iter().any(|open| open == dimension))
}

/// `server_stopped`.
pub fn stopped() {
    lock(&FLAT).clear();
    *waiting::lock(&PLACED) = Waiting::new();
}

/// `level_tick_post` on a server: fills the spawners and chests of the spider trees whose chunk is loaded.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let ready = waiting::ready(host, &PLACED, &NESTS, |host, level, at| {
        level.is_loaded(host, at)
    });
    for at in ready {
        fill(host, level, at);
    }
}

fn fill(host: &mut dyn ServerHost, level: LevelRef, spawner: [i32; 3]) {
    let Some([spawner_block, chest_block]) = NEST.get() else {
        return;
    };
    let [x, y, z] = spawner;
    let chest = [x, y - 1, z];
    for (at, block, data) in [
        (spawner, *spawner_block, spider_data()),
        (chest, *chest_block, loot_data()),
    ] {
        // Someone may have taken it since.
        if level.block(host, at) != Some(block) {
            continue;
        }
        filling::fill(host, level, at, data, "the spider tree's block");
    }
}

/// What a chest saves until it is first opened. `set_loot_table` does nothing for the game's own chests.
fn loot_data() -> Compound {
    [("LootTable".into(), Tag::String(LOOT.into()))].into()
}

/// What a spawner saves when it makes cave spiders.
fn spider_data() -> Compound {
    let entity = Tag::compound([("id", Tag::String(SPIDER.into()))]);
    [("SpawnData".into(), Tag::compound([("entity", entity)]))].into()
}

/// The generator of a chunk's tree roll: the same for both trees, and for the chunk whenever it is made.
fn chunk_rng(seed: i64, [x, _, z]: [i32; 3]) -> XorShift64 {
    let chunk = (u64::from((x >> 4) as u32) << 32) | u64::from((z >> 4) as u32);
    let mut mixed = seed as u64 ^ chunk.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    XorShift64::new(mixed ^ (mixed >> 31))
}

/// Keeps the chunks that try to grow this tree.
struct Chance(ChunkTree);

impl PlacementModifierType for Chance {
    fn positions(
        &self,
        context: &mut dyn PlacementModifierContext,
        origin: [i32; 3],
    ) -> Result<Vec<[i32; 3]>, FeatureError> {
        let flat = is_flat(context.dimension());
        let mut rng = chunk_rng(context.seed().unwrap_or(0), origin);
        let grows = chunk_tree(&mut rng, flat, WOODED) == Some(self.0);
        Ok(if grows { vec![origin] } else { Vec::new() })
    }
}

struct Blocks {
    log: BlockKey,
    leaves: BlockKey,
    other_log: BlockKey,
    other_leaves: BlockKey,
    soil: [BlockKey; 2],
    spawner: BlockKey,
    chest: BlockKey,
    web: BlockKey,
}

impl Blocks {
    fn here(&self, world: &mut dyn FeatureContext, pos: [i32; 3]) -> Here {
        // Reading outside the region would end the feature.
        if !world.ensure_can_write(pos) {
            return Here::Other;
        }
        let Some(state) = world.block(pos) else {
            return Here::Other;
        };
        let block = state.block();
        if world.is_air(state) {
            Here::Free
        } else if block == self.leaves || block == self.other_leaves {
            Here::Leaves
        } else if block == self.log || block == self.other_log {
            Here::Log
        } else if self.soil.contains(&block) {
            Here::Soil
        } else {
            Here::Other
        }
    }
}

fn axis_name(axis: LogAxis) -> &'static str {
    match axis {
        LogAxis::X => "x",
        LogAxis::Y => "y",
        LogAxis::Z => "z",
    }
}

/// Puts a block, unless the feature may not write there.
fn put(world: &mut dyn FeatureContext, at: [i32; 3], state: BlockState) {
    if world.ensure_can_write(at) {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        world.set_block(at, state, flags);
    }
}

struct Greatwood(Blocks);

impl FeatureType for Greatwood {
    fn place(
        &self,
        world: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let blocks = &self.0;
        let mut rng = XorShift64::new(world.random().next_long() as u64);
        let ground = RefCell::new(&mut *world);
        let grown = generate_greatwood(&mut rng, origin, |at| {
            blocks.here(&mut **ground.borrow_mut(), at)
        });
        let Some(grown) = grown else {
            return Ok(false);
        };
        for (at, axis) in grown.tree.logs {
            let state = world.state_with(blocks.log, &[("axis", axis_name(axis))]);
            put(world, at, state);
        }
        let leaves = world.state(blocks.leaves);
        for at in grown.tree.leaves {
            put(world, at, leaves);
        }
        if let Some(spiders) = grown.spiders {
            let spawner = world.state(blocks.spawner);
            put(world, spiders.spawner, spawner);
            let chest = world.state(blocks.chest);
            put(world, spiders.chest, chest);
            let web = world.state(blocks.web);
            for at in spiders.webs {
                put(world, at, web);
            }
            match world.dimension().map(str::to_string) {
                Some(dimension) => waiting::lock(&PLACED).push(&dimension, spiders.spawner),
                None => log::warn!("the spider tree at {origin:?} is in no known dimension"),
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use tc::worldgen::biomes::trees_generate;

    fn json(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn one_chunk_in_twenty_without_a_silverwood_has_a_greatwood() {
        let (mut silverwoods, mut greatwoods) = (0, 0);
        for x in -200..200 {
            for z in -200..200 {
                let origin = [x * 16, 0, z * 16];
                let tree = chunk_tree(&mut chunk_rng(42, origin), false, WOODED);
                let corner = [x * 16 + 15, 90, z * 16 + 15];
                assert_eq!(tree, chunk_tree(&mut chunk_rng(42, corner), false, WOODED));
                assert_eq!(chunk_tree(&mut chunk_rng(42, origin), true, WOODED), None);
                match tree {
                    Some(ChunkTree::Silverwood) => silverwoods += 1,
                    Some(ChunkTree::Greatwood) => greatwoods += 1,
                    None => {}
                }
            }
        }
        // Of 160000: 1600 and 7920.
        assert!((1400..1800).contains(&silverwoods), "{silverwoods}");
        assert!((7500..8350).contains(&greatwoods), "{greatwoods}");
    }

    #[test]
    fn it_generates_in_the_biomes_of_the_silverwood_flag() {
        let feature = json(include_str!(
            "../../../../content/data/thaumrust_3/worldgen/feature/greatwood_tree.json"
        ));
        assert_eq!(feature["type"], "thaumrust_3:greatwood");
        let placed = json(include_str!(
            "../../../../content/data/thaumrust_3/worldgen/placed_feature/greatwood_tree.json"
        ));
        assert_eq!(placed["feature"], "thaumrust_3:greatwood_tree");
        let placement = &placed["placement"];
        assert_eq!(placement[0]["type"], "thaumrust_3:greatwood_chunk");
        assert_eq!(placement[3]["type"], "minecraft:biome");
        let added = json(include_str!(
            "../../../../content/data/thaumrust_3/neoforge/biome_modifier/greatwood_tree.json"
        ));
        assert_eq!(added["features"][0], "thaumrust_3:greatwood_tree");
        let mut biomes: Vec<&str> = added["biomes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap())
            .collect();
        biomes.sort_unstable();
        assert!(biomes.iter().all(|id| trees_generate(id)));
        // Every biome with the flag, and so no taiga.
        let expected = [
            "minecraft:birch_forest",
            "minecraft:dark_forest",
            "minecraft:flower_forest",
            "minecraft:forest",
            "minecraft:ice_spikes",
            "minecraft:old_growth_birch_forest",
            "minecraft:pale_garden",
            "minecraft:plains",
            "minecraft:river",
            "minecraft:snowy_plains",
            "minecraft:sparse_jungle",
            "minecraft:sunflower_plains",
            "minecraft:windswept_forest",
        ];
        assert_eq!(biomes, expected);
    }

    #[test]
    fn unfilled_nests_are_saved() {
        let codec = NESTS.codec.as_ref().unwrap();
        let nests = vec![[1, -2, 3], [-40, 70, 5]];
        let saved = (codec.encode)(&nests).unwrap();
        assert_eq!((codec.decode)(&saved).unwrap(), nests);
    }

    #[test]
    fn the_spawner_makes_cave_spiders_and_the_chest_has_dungeon_loot() {
        let entity = Tag::compound([("id", Tag::String("minecraft:cave_spider".into()))]);
        let expected = Tag::compound([("entity", entity)]);
        assert_eq!(spider_data().get(&"SpawnData".into()), Some(&expected));
        let table = Tag::String("minecraft:chests/simple_dungeon".into());
        assert_eq!(loot_data().get(&"LootTable".into()), Some(&table));
    }
}
