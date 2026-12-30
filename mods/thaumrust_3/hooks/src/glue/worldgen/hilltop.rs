//! Hilltop stones (`ThaumcraftWorldGenerator#generateSurface`, `WorldGenHilltopStones`) in the world: the blocks
//! of `tc::worldgen::hilltop`, the wisp spawner, the chest and the unstable node over them.
//!
//! `queue.rs` calls [`step`] once per new chunk without a mound. The feature `hilltop_stones` is for `/place`: a
//! feature can neither fill a block entity nor make a node, so it only checks the site and [`tick`] builds.

use std::cell::RefCell;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::aura::node::NodeType;
use tc::obsidian_totem::Look;
use tc::worldgen::hilltop::{Cling, Here, Piece, Placement, layout, node, site_is_valid};

use super::queue::NewChunk;
use crate::glue::aura;

const LOOT: &str = "thaumrust_3:chests/hilltop_stones";
const WISP: &str = "thaumrust_3:wisp";
/// One chunk without a mound in this many tries.
const ODDS: u64 = 3;
/// No stones with an unstable node this near.
const UNSTABLE_RANGE: i32 = 250;
/// How far from the middle the vines reach.
const REACH: i32 = 4;

/// By today's block ids. The original knows stone, grass and dirt; the kinds that have since taken their place in
/// the terrain count as them, as they do for the mounds.
const KINDS: [(&str, Here); 13] = [
    ("minecraft:stone", Here::Ground),
    ("minecraft:granite", Here::Ground),
    ("minecraft:diorite", Here::Ground),
    ("minecraft:andesite", Here::Ground),
    ("minecraft:grass_block", Here::Ground),
    ("minecraft:podzol", Here::Ground),
    ("minecraft:dirt", Here::Ground),
    ("minecraft:coarse_dirt", Here::Ground),
    ("minecraft:snow", Here::Snow),
    ("minecraft:short_grass", Here::TallGrass),
    ("minecraft:fern", Here::TallGrass),
    ("minecraft:dandelion", Here::Flower),
    ("minecraft:poppy", Here::Flower),
];

/// The biomes where it snows (`BiomeGenBase#getEnableSnow`, the original's `c()`), and those since made of them.
const SNOWY: [&str; 11] = [
    "minecraft:snowy_plains",
    "minecraft:ice_spikes",
    "minecraft:snowy_taiga",
    "minecraft:snowy_beach",
    "minecraft:snowy_slopes",
    "minecraft:grove",
    "minecraft:frozen_peaks",
    "minecraft:jagged_peaks",
    "minecraft:frozen_river",
    "minecraft:frozen_ocean",
    "minecraft:deep_frozen_ocean",
];

/// Stones a feature asked for.
struct Wanted {
    dimension: String,
    centre: [i32; 3],
    seed: u64,
}

/// Built by the next tick of their level. Not saved: the feature is not in the generation of any biome.
static WANTED: Mutex<Vec<Wanted>> = Mutex::new(Vec::new());

fn wanted() -> MutexGuard<'static, Vec<Wanted>> {
    WANTED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    let kinds = KINDS.map(|(id, here)| (r.block_key(id), here));
    r.register_feature_type("hilltop_stones", Vec::new(), Stones(kinds));
}

/// `server_stopped`.
pub fn stopped() {
    wanted().clear();
}

/// `level_tick_post` on a server: builds what the feature asked for.
pub fn tick(host: &mut dyn ServerHost) {
    if wanted().is_empty() {
        return;
    }
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    let ready: Vec<Wanted> = wanted()
        .extract_if(.., |stones| {
            stones.dimension == dimension && is_loaded(host, level, stones.centre)
        })
        .collect();
    for stones in ready {
        let mut rng = XorShift64::new(stones.seed);
        build(host, level, stones.centre, &mut rng);
    }
}

fn is_loaded(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    [-REACH, REACH].iter().all(|dx| {
        [-REACH, REACH]
            .iter()
            .all(|dz| level.is_loaded(host, [x + dx, y, z + dz]))
    })
}

/// Builds the hilltop stones of a new chunk without a mound, and their unstable node: one time in three, where
/// they fit; not called in a flat world. `column` is where the site starts, `[x, z]` in blocks. True if it made
/// the node.
pub fn step(
    host: &mut dyn ServerHost,
    new: &NewChunk,
    column: [i32; 2],
    rng: &mut XorShift64,
) -> bool {
    if !tries(rng) {
        return false;
    }
    let [x, z] = column;
    let heights = host.surface_heights(host.dimension(), &[(x, z)], Heightmap::MotionBlocking);
    let Some(y) = heights.ok().and_then(|found| found.first().copied()?) else {
        log::error!("no hilltop stones at {column:?}: the surface was not read");
        return false;
    };
    let centre = [x, y, z];
    !aura::is_nearby(host, centre, UNSTABLE_RANGE, Some(NodeType::Unstable))
        && build(host, new.level, centre, rng)
}

fn tries(rng: &mut XorShift64) -> bool {
    rng.below(ODDS) == 0
}

/// Places the stones with their platform's middle at `centre`, and the node, if the site fits. True if it made
/// the node.
fn build(
    host: &mut dyn ServerHost,
    level: LevelRef,
    centre: [i32; 3],
    rng: &mut XorShift64,
) -> bool {
    let biome = level.biome_at(host, centre).unwrap_or_default();
    let found = |pos| match level.block(host, pos) {
        Some(block) => here(&block.id(host)),
        None => Here::Other,
    };
    let Some(mut stones) = layout(rng, found, centre, is_snowy(&biome)) else {
        return false;
    };
    // The vines last: by then all they cling to is there.
    stones.sort_by_key(|placement| matches!(placement.piece, Piece::Vine(_)));
    for placement in &stones {
        put(host, level, &stones, *placement, top_block(&biome));
    }
    let (pos, vis) = node(rng, centre);
    let middle = pos.map(|c| f64::from(c) + 0.5);
    aura::add_node(host, i32::from(vis), NodeType::Unstable, middle).is_some()
}

fn put(
    host: &mut dyn ServerHost,
    level: LevelRef,
    stones: &[Placement],
    placement: Placement,
    top_block: &str,
) {
    let Placement { pos, piece } = placement;
    let name = state_name(stones, placement, top_block);
    let Some(state) = host.block_state_id(&name) else {
        log::error!("the hilltop stones at {pos:?} lack a block: there is no {name}");
        return;
    };
    let mut flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::SUPPRESS_DROPS;
    // A totem's own part sets its look as it is placed, so the one below must hear of the next.
    if piece != Piece::ObsidianTotem {
        flags = flags | BlockUpdateFlags::KNOWN_SHAPE;
    }
    if let Err(error) = level.set_block(host, pos, state, flags) {
        log::error!("the hilltop stones' {name} at {pos:?} was not placed: {error:?}");
        return;
    }
    let data = match piece {
        Piece::WispSpawner => wisp_data(),
        Piece::Chest(loot) => loot_data(loot.loot_seeds[0]),
        _ => return,
    };
    let filled = host
        .block_entity(level, pos)
        .map(|entity| entity.merge_data(host, data));
    if !matches!(filled, Some(Ok(true))) {
        log::error!("the hilltop stones' {name} at {pos:?} was not filled: {filled:?}");
    }
}

/// The block state of a piece, by name.
fn state_name(stones: &[Placement], placement: Placement, top_block: &str) -> String {
    let pos = placement.pos;
    let is_totem = |up: i32| {
        let at = [pos[0], pos[1] + up, pos[2]];
        stones
            .iter()
            .any(|other| other.pos == at && other.piece == Piece::ObsidianTotem)
    };
    match placement.piece {
        Piece::ObsidianTile => "thaumrust_3:obsidian_tile".into(),
        Piece::MossyCobblestone => "minecraft:mossy_cobblestone".into(),
        Piece::TopBlock => top_block.into(),
        Piece::ObsidianTotem => Look::of(is_totem(1), is_totem(-1), pos).state(),
        Piece::Vine(cling) => format!(
            "minecraft:vine[east={},north={},south={},up=false,west={}]",
            cling == Cling::East,
            cling == Cling::North,
            cling == Cling::South,
            cling == Cling::West
        ),
        Piece::WispSpawner => "minecraft:spawner".into(),
        Piece::Chest(_) => "minecraft:chest".into(),
    }
}

fn here(id: &str) -> Here {
    if matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    ) {
        return Here::Air;
    }
    KINDS
        .iter()
        .find(|(known, _)| *known == id)
        .map_or(Here::Other, |(_, here)| *here)
}

fn is_snowy(biome: &str) -> bool {
    SNOWY.contains(&biome)
}

/// What a biome's ground is covered with (`BiomeGenBase#topBlock`). The engine does not tell it, so another
/// mod's biome has grass, the original's default too.
fn top_block(biome: &str) -> &'static str {
    match biome {
        "minecraft:desert" | "minecraft:beach" | "minecraft:snowy_beach" => "minecraft:sand",
        "minecraft:badlands" | "minecraft:eroded_badlands" => "minecraft:red_sand",
        "minecraft:mushroom_fields" => "minecraft:mycelium",
        "minecraft:mangrove_swamp" => "minecraft:mud",
        "minecraft:stony_peaks" | "minecraft:stony_shore" => "minecraft:stone",
        "minecraft:grove"
        | "minecraft:snowy_slopes"
        | "minecraft:frozen_peaks"
        | "minecraft:jagged_peaks" => "minecraft:snow_block",
        _ => "minecraft:grass_block",
    }
}

/// What a chest saves until it is first opened. The table holds the dungeon loot twice and the tool.
fn loot_data(seed: u64) -> Compound {
    [
        ("LootTable".into(), Tag::String(LOOT.into())),
        ("LootTableSeed".into(), Tag::Long(seed as i64)),
    ]
    .into()
}

/// What a spawner saves when it makes wisps.
fn wisp_data() -> Compound {
    let entity = Tag::compound([("id", Tag::String(WISP.into()))]);
    [("SpawnData".into(), Tag::compound([("entity", entity)]))].into()
}

/// The feature, with the blocks it tells apart.
struct Stones([(BlockKey, Here); KINDS.len()]);

impl Stones {
    fn here(&self, world: &mut dyn FeatureContext, pos: [i32; 3]) -> Here {
        // Reading outside the region would end the feature.
        if !world.ensure_can_write(pos) {
            return Here::Other;
        }
        let Some(state) = world.block(pos) else {
            return Here::Other;
        };
        if world.is_air(state) {
            return Here::Air;
        }
        let block = state.block();
        self.0
            .iter()
            .find(|(known, _)| *known == block)
            .map_or(Here::Other, |(_, here)| *here)
    }
}

impl FeatureType for Stones {
    fn place(
        &self,
        world: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let ground = RefCell::new(&mut *world);
        if !site_is_valid(|pos| self.here(&mut **ground.borrow_mut(), pos), origin) {
            return Ok(false);
        }
        let Some(dimension) = world.dimension().map(str::to_string) else {
            log::warn!("the hilltop stones at {origin:?} are in no known dimension");
            return Ok(false);
        };
        let seed = world.random().next_long() as u64;
        wanted().push(Wanted {
            dimension,
            centre: origin,
            seed,
        });
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const CENTRE: [i32; 3] = [100, 90, -20];

    fn json(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    fn flat([_, y, _]: [i32; 3]) -> Here {
        if y < CENTRE[1] {
            Here::Ground
        } else {
            Here::Air
        }
    }

    #[test]
    fn one_chunk_in_three_tries() {
        let mut rng = XorShift64::new(11);
        let tried = (0..30_000).filter(|_| tries(&mut rng)).count();
        assert!((9_600..10_400).contains(&tried), "{tried}");
    }

    #[test]
    fn todays_blocks_are_told_apart() {
        for (id, expected) in [
            ("air", Here::Air),
            ("stone", Here::Ground),
            ("grass_block", Here::Ground),
            ("dirt", Here::Ground),
            ("snow", Here::Snow),
            ("short_grass", Here::TallGrass),
            ("poppy", Here::Flower),
            ("snow_block", Here::Other),
            ("sandstone", Here::Other),
            ("oak_planks", Here::Other),
        ] {
            assert_eq!(here(&format!("minecraft:{id}")), expected, "{id}");
        }
    }

    #[test]
    fn snow_and_the_top_block_follow_the_biome() {
        assert!(is_snowy("minecraft:snowy_plains"));
        assert!(!is_snowy("minecraft:plains"));
        assert!(!is_snowy("minecraft:taiga"));
        assert_eq!(top_block("minecraft:plains"), "minecraft:grass_block");
        assert_eq!(top_block("minecraft:desert"), "minecraft:sand");
        assert_eq!(top_block("othermod:meadow"), "minecraft:grass_block");
    }

    #[test]
    fn each_pillar_is_carved_at_its_top_only() {
        for seed in 1..200 {
            let stones = layout(&mut XorShift64::new(seed), flat, CENTRE, false).unwrap();
            let totems: Vec<String> = stones
                .iter()
                .filter(|placement| placement.piece == Piece::ObsidianTotem)
                .map(|placement| state_name(&stones, *placement, "minecraft:sand"))
                .collect();
            let count = |part| totems.iter().filter(|name| name.contains(part)).count();
            assert_eq!(count("part=top"), 8);
            assert_eq!(count("part=body"), totems.len() - 8);
        }
    }

    #[test]
    fn a_vine_clings_to_the_block_beside_it() {
        let mut vines = 0;
        for seed in 1..200 {
            let stones = layout(&mut XorShift64::new(seed), flat, CENTRE, false).unwrap();
            for placement in &stones {
                let Piece::Vine(cling) = placement.piece else {
                    continue;
                };
                let (side, dx, dz) = match cling {
                    Cling::East => ("east=true", 1, 0),
                    Cling::West => ("west=true", -1, 0),
                    Cling::South => ("south=true", 0, 1),
                    Cling::North => ("north=true", 0, -1),
                };
                let name = state_name(&stones, *placement, "minecraft:sand");
                assert!(name.contains(side), "{name}");
                assert_eq!(name.matches("=true").count(), 1);
                let [x, y, z] = placement.pos;
                let held = stones.iter().any(|other| other.pos == [x + dx, y, z + dz]);
                assert!(held, "{placement:?}");
                vines += 1;
            }
        }
        assert!(vines > 0);
    }

    #[test]
    fn the_spawner_makes_wisps_and_the_chest_has_our_table() {
        let entity = Tag::compound([("id", Tag::String("thaumrust_3:wisp".into()))]);
        let expected = Tag::compound([("entity", entity)]);
        assert_eq!(wisp_data().get(&"SpawnData".into()), Some(&expected));
        let table = Tag::String("thaumrust_3:chests/hilltop_stones".into());
        assert_eq!(loot_data(3).get(&"LootTable".into()), Some(&table));
    }

    #[test]
    fn the_chest_has_dungeon_loot_twice_and_one_time_in_ten_a_tool() {
        let table = json(include_str!(
            "../../../../content/data/thaumrust_3/loot_table/chests/hilltop_stones.json"
        ));
        let dungeon = &table["pools"][0];
        assert_eq!(dungeon["rolls"], 2);
        let of = &dungeon["entries"][0]["value"];
        assert_eq!(of, "minecraft:chests/simple_dungeon");
        let mut pools = table["pools"].as_array().unwrap().iter();
        let tools = pools
            .find(|pool| {
                let mut entries = pool["entries"].as_array().unwrap().iter();
                entries.any(|entry| entry["type"] == "minecraft:item")
            })
            .unwrap();
        assert_eq!(tools["rolls"], 1);
        let weights: Vec<(bool, u64)> = tools["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| {
                let is_tool = entry["type"] == "minecraft:item";
                (is_tool, entry["weight"].as_u64().unwrap())
            })
            .collect();
        let expected = [45, 1, 1, 1, 1, 1].map(|weight| (weight == 1, weight));
        assert_eq!(weights, expected);
    }

    #[test]
    fn the_feature_is_ours() {
        let feature = json(include_str!(
            "../../../../content/data/thaumrust_3/worldgen/feature/hilltop_stones.json"
        ));
        assert_eq!(feature["type"], "thaumrust_3:hilltop_stones");
    }
}
