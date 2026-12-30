//! The wild hives: what a scoop gets out of one, and where they grow (`BlockBeehives`, `HiveDecorator`).

use super::bees::bee_item;
use super::engine_stack;
use fo::bees::hives::{self, Drop, Ground, HIVES, Hive};
use fo::bees::{Bee, Caste};
use fo::genetics::below;
use fo::genetics::climate::{self, Humidity, Temperature};
use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::{Game, Stack};
use std::sync::atomic::{AtomicU64, Ordering};

const SCOOP: &str = "forestry:scoop";
const SWARM: &str = "forestry:beehive_swarm";

pub fn register(r: &mut dyn Registrar) {
    for hive in HIVES {
        let block = r.block_key(hive.block);
        r.block_part(block, Comb(hive));
    }
    let entity = r
        .block_entity_type("beehive_swarm")
        .blocks(&["beehive_swarm"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Swarm) {
        log::error!("{SWARM}: {error:?}");
    }
    let swarm = r.block_key(SWARM);
    r.block_container(
        &swarm,
        ModContainer {
            slots: 2,
            menu: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            faces: Default::default(),
        },
    );
    let hives = Hives {
        blocks: HIVES.iter().map(|hive| r.block_key(hive.block)).collect(),
        snow: r.block_key("minecraft:snow"),
    };
    r.register_feature_type("hives", Vec::new(), hives);
}

fn dice(at: [i32; 3]) -> XorShift64 {
    static BROKEN: AtomicU64 = AtomicU64::new(1);
    let nth = BROKEN.fetch_add(1, Ordering::Relaxed);
    super::rolls(at.iter().fold(nth, |seed, &v| {
        seed.wrapping_mul(0x9E37_79B9).wrapping_add(v as u64)
    }))
}

/// What the hive holds, as stacks.
fn inside(hive: &Hive, at: [i32; 3]) -> Vec<Stack> {
    let found = hives::harvest(hive, 0, &mut dice(at)).into_iter();
    found
        .map(|drop| match drop {
            Drop::Bee(caste, bee) => {
                let held = bee_item(caste, &bee);
                Stack {
                    item: held.item_id,
                    count: held.count,
                    damage: 0,
                    extra: held.extra,
                }
            }
            Drop::Item(item, count) => Stack {
                item: item.to_string(),
                count,
                damage: 0,
                extra: None,
            },
        })
        .collect()
}

/// A hive block. It has no loot table, so only what is here ever comes out of it.
struct Comb(&'static Hive);

#[mod_api::horizon_part]
impl BlockPart for Comb {
    /// The scoop's wear is its item's own tool component.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        if !event.will_harvest {
            return None;
        }
        let tool = event.tool?;
        let mut game = Game::new(host)?.with_player(event.player, None);
        if game.stack(tool).item != SCOOP || game.is_creative() {
            return None;
        }
        let pos = event.pos;
        for stack in inside(self.0, pos) {
            game.pop_resource(pos, stack);
        }
        None
    }

    fn can_entity_destroy(&self, _: &dyn Host, _: &mut CanEntityDestroyEvent) -> Option<bool> {
        Some(false)
    }

    /// An explosion asks no tool; the original keeps each drop with one chance in the blast's size.
    // shortcut: the size is taken as 4 (TNT), until a blast tells its own
    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let mut rng = dice(pos);
        for stack in inside(self.0, pos) {
            if rng.next_u64().is_multiple_of(4) {
                game.pop_resource(pos, stack);
            }
        }
    }
}

/// A swarm's hive: the scoop gets the bees that are in it, whoever put them there (`TileSwarm`).
struct Swarm;

#[mod_api::horizon_part]
impl BlockPart for Swarm {
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let pos = event.pos;
        let mut game = Game::new(host)?.with_player(event.player, None);
        let scooped = event.will_harvest
            && event
                .tool
                .is_some_and(|tool| game.stack(tool).item == SCOOP)
            && !game.is_creative();
        for (slot, stack) in game.item_slots(pos).into_iter().enumerate() {
            let Some(stack) = stack else {
                continue;
            };
            // Emptied first: without a scoop the bees are lost, and none falls out twice.
            if game.set_item_slot(pos, slot as u32, None) && scooped {
                let stack = game.stack(&stack);
                game.pop_resource(pos, stack);
            }
        }
        None
    }

    fn can_entity_destroy(&self, _: &dyn Host, _: &mut CanEntityDestroyEvent) -> Option<bool> {
        Some(false)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Swarm {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
}

/// `HiveDecorator.genHive` with a swarmer's princess: four tries in one chunk within 40 blocks.
pub fn settle(game: &mut Game, near: [i32; 3], princess: &Bee, rng: &mut XorShift64) -> bool {
    let mut chunk = |at: i32| (at + below(rng, 80) - 40) & !15;
    let corner = [chunk(near[0]), chunk(near[2])];
    let (bottom, height) = game.native_world_height();
    (0..4).any(|_| {
        let [x, z] = corner.map(|at| at + below(rng, 16));
        if !game.is_loaded([x, bottom, z]) {
            return false;
        }
        let through = |name: &str| name.ends_with("leaves") || replaceable(name);
        let ground = (bottom..bottom + height)
            .rev()
            .map(|y| (y, game.native_block([x, y, z])))
            .find(|(_, name)| !through(name));
        let Some((y, name)) = ground else {
            return false;
        };
        let pos = [x, y + 1, z];
        if !hives::SOIL.contains(&name.as_str())
            || !replaceable(&game.native_block(pos))
            || !game.set_block(pos, SWARM)
        {
            return false;
        }
        let stack = engine_stack(game, &bee_item(Caste::Princess, princess));
        stack.is_some() && game.set_item_slot(pos, 0, stack)
    })
}

/// The vanilla biomes a hive can ask about; another mod's counts as mild (`climate::of_biome`).
#[rustfmt::skip]
const BIOMES: &[&str] = &[
    "badlands", "bamboo_jungle", "beach", "birch_forest", "cherry_grove", "cold_ocean", "dark_forest",
    "deep_cold_ocean", "deep_dark", "deep_frozen_ocean", "deep_lukewarm_ocean", "deep_ocean", "desert",
    "dripstone_caves", "end_barrens", "end_highlands", "end_midlands", "eroded_badlands", "flower_forest",
    "forest", "frozen_ocean", "frozen_peaks", "frozen_river", "grove", "ice_spikes", "jagged_peaks",
    "jungle", "lukewarm_ocean", "lush_caves", "mangrove_swamp", "meadow", "mushroom_fields", "ocean",
    "old_growth_birch_forest", "old_growth_pine_taiga", "old_growth_spruce_taiga", "pale_garden",
    "plains", "river", "savanna", "savanna_plateau", "small_end_islands", "snowy_beach", "snowy_plains",
    "snowy_slopes", "snowy_taiga", "sparse_jungle", "stony_peaks", "stony_shore", "sunflower_plains",
    "swamp", "taiga", "the_end", "warm_ocean", "windswept_forest", "windswept_gravelly_hills",
    "windswept_hills", "windswept_savanna", "wooded_badlands",
];

/// The (temperature, rainfall) of the biome at a place in the chunk being made.
fn biome_climate(world: &mut dyn FeatureContext, [x, y, z]: [i32; 3]) -> (f32, f32) {
    let quart = [x >> 2, y >> 2, z >> 2];
    let found = BIOMES
        .iter()
        .find(|name| world.noise_biome_is(quart, &format!("minecraft:{name}")) == Some(true));
    climate::of_biome(found.copied().unwrap_or_default())
}

fn name(world: &mut dyn FeatureContext, pos: [i32; 3]) -> String {
    let Some(state) = world.block(pos) else {
        return String::new();
    };
    let name = world.metadata().name(state.block());
    name.unwrap_or_default().to_string()
}

fn leaves(world: &mut dyn FeatureContext, pos: [i32; 3]) -> bool {
    name(world, pos).ends_with("leaves")
}

/// `HiveGen.canReplace`: air, what a block may take the place of but no fluid, and plants.
fn replaceable(name: &str) -> bool {
    #[rustfmt::skip]
    const PLANTS: [&str; 24] = [
        "short_grass", "tall_grass", "fern", "large_fern", "dead_bush", "vine", "snow", "bush",
        "leaf_litter", "dandelion", "poppy", "blue_orchid", "allium", "azure_bluet", "red_tulip",
        "orange_tulip", "white_tulip", "pink_tulip", "oxeye_daisy", "cornflower",
        "lily_of_the_valley", "sunflower", "lilac", "peony",
    ];
    name.strip_prefix("minecraft:").is_some_and(|name| {
        PLANTS.contains(&name)
            || name.ends_with("_sapling")
            || name == "air"
            || name.ends_with("_air")
    })
}

fn free(world: &mut dyn FeatureContext, pos: [i32; 3]) -> bool {
    world.block(pos).is_some_and(|state| world.is_air(state)) || replaceable(&name(world, pos))
}

/// Where the hive would go in this column (`HiveGenTree`, `HiveGenGround`), if it can.
fn place_in(world: &mut dyn FeatureContext, hive: &Hive, x: i32, z: i32) -> Option<i32> {
    let bottom = world.min_y()?;
    let mut y = world.height(HeightmapType::MotionBlocking, x, z)?;
    match hive.ground {
        Ground::Tree => {
            y -= 1;
            if !leaves(world, [x, y, z]) {
                return None;
            }
            while y > bottom && leaves(world, [x, y, z]) {
                y -= 1;
            }
            let fits = free(world, [x, y, z])
                && leaves(world, [x, y + 1, z])
                && free(world, [x, y - 1, z]);
            fits.then_some(y)
        }
        Ground::Blocks(ground) => {
            while y > bottom && (leaves(world, [x, y - 1, z]) || free(world, [x, y - 1, z])) {
                y -= 1;
            }
            let on = name(world, [x, y - 1, z]);
            (free(world, [x, y, z]) && ground.contains(&on.as_str())).then_some(y)
        }
    }
}

fn set(world: &mut dyn FeatureContext, pos: [i32; 3], key: BlockKey) -> bool {
    if !world.ensure_can_write(pos) {
        return false;
    }
    let state = world.state(key);
    world.set_block(pos, state, BlockUpdateFlags::CLIENTS)
}

/// One hive's try at a chunk (`HiveDecorator.genHive`).
fn grow(
    world: &mut dyn FeatureContext,
    (hive, block, snow): (&Hive, BlockKey, BlockKey),
    [x, z]: [i32; 2],
    end: bool,
) -> bool {
    if hive.chance < world.random().next_float() * 100.0 {
        return false;
    }
    let sea = world.sea_level().unwrap_or(63);
    let wet = Humidity::of(biome_climate(world, [x, sea, z]).1);
    for _ in 0..4 {
        let at = [
            x + world.random().next_int_bound(16),
            z + world.random().next_int_bound(16),
        ];
        let Some(y) = place_in(world, hive, at[0], at[1]) else {
            continue;
        };
        let pos = [at[0], y, at[1]];
        let heat = Temperature::of(biome_climate(world, pos).0);
        if !hives::fits(hive, heat, wet, end, false) || !set(world, pos, block) {
            continue;
        }
        let above = [pos[0], y + 1, pos[2]];
        if hive.snow && world.block(above).is_some_and(|state| world.is_air(state)) {
            set(world, above, snow);
        }
        return true;
    }
    false
}

/// All the hives of a new chunk: in a shuffled order, the first that grows ends it.
struct Hives {
    /// The hive blocks, in the order of `HIVES`.
    blocks: Vec<BlockKey>,
    snow: BlockKey,
}

impl FeatureType for Hives {
    fn place(
        &self,
        world: &mut dyn FeatureContext,
        [x, _, z]: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let dimension = world.dimension().unwrap_or_default().to_string();
        if dimension == "minecraft:the_nether" {
            return Ok(false);
        }
        let end = dimension == "minecraft:the_end";
        let mut order: Vec<(&Hive, BlockKey)> =
            HIVES.iter().zip(self.blocks.iter().copied()).collect();
        for at in (1..order.len()).rev() {
            let other = world.random().next_int_bound(at as i32 + 1) as usize;
            order.swap(at, other);
        }
        let corner = [x & !15, z & !15];
        Ok(order
            .into_iter()
            .any(|(hive, block)| grow(world, (hive, block, self.snow), corner, end)))
    }
}
