//! Burial mounds (`ThaumcraftWorldGenerator#generateSurface`, `WorldGenMound`): the chunk's roll, the site check,
//! the structure template and the dark node in its middle. `queue.rs` calls [`is_chosen`] and [`step`] once per
//! new chunk.
//!
//! The feature `burial_mound` is for `/place`: a feature can neither fill a block entity nor make a node, so it
//! only checks the site and [`tick`] builds.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::aura::node::NodeType;

use super::queue::NewChunk;
use crate::glue::aura;

const TEMPLATE: &str = "thaumrust_3:burial_mound";
/// How far the template's lowest layer lies below the surface.
const DEPTH: i32 = 9;
/// The node, from the template's low corner.
const NODE: [i32; 3] = [9, 8, 9];
/// No mound with a dark node this near to its own.
const DARK_RANGE: i32 = 250;
/// One chunk in this many rolls a mound.
const CHANCE: i32 = 100;
/// Sets the mound's roll apart from other uses of the chunk's random.
const SALT: i64 = 957_234_911;
/// The centre and the corners, as x and z from the low corner.
const SITE_POINTS: [[i32; 2]; 5] = [[9, 9], [0, 0], [18, 0], [0, 18], [18, 18]];

/// How far the mound and the neighbours it shapes reach, as x or z from the low corner. No chunk fits between two.
const REACH: [i32; 3] = [-1, 9, 19];

/// What the site check knows but for air, by today's block ids. The original knows stone, grass and dirt; the
/// kinds that have since taken their place in the terrain count as them.
const KINDS: [(&str, Here); 11] = [
    ("minecraft:stone", Here::Ground),
    ("minecraft:granite", Here::Ground),
    ("minecraft:diorite", Here::Ground),
    ("minecraft:andesite", Here::Ground),
    ("minecraft:grass_block", Here::Ground),
    ("minecraft:podzol", Here::Ground),
    ("minecraft:dirt", Here::Ground),
    ("minecraft:coarse_dirt", Here::Ground),
    ("minecraft:snow", Here::Cover),
    ("minecraft:short_grass", Here::Cover),
    ("minecraft:fern", Here::Cover),
];

/// A mound a feature asked for.
struct Wanted {
    dimension: String,
    /// The low corner's column at the surface.
    start: [i32; 3],
    seed: u64,
}

/// Built by the next tick of their level. Not saved: the feature is not in the generation of any biome.
static WANTED: Mutex<Vec<Wanted>> = Mutex::new(Vec::new());

fn wanted() -> MutexGuard<'static, Vec<Wanted>> {
    WANTED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    let kinds = KINDS.map(|(id, here)| (r.block_key(id), here));
    r.register_feature_type("burial_mound", Vec::new(), Mound(kinds));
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
        .extract_if(.., |mound| {
            mound.dimension == dimension && is_loaded(host, level, mound.start)
        })
        .collect();
    for Wanted { start, seed, .. } in ready {
        let [x, surface, z] = start;
        raise(host, level, [x, z], surface, &mut XorShift64::new(seed));
    }
}

fn is_loaded(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    REACH.iter().all(|dx| {
        REACH
            .iter()
            .all(|dz| level.is_loaded(host, [x + dx, y, z + dz]))
    })
}

/// Whether the site of a new chunk is a mound, else hilltop stones: one chunk in 100 by its own seed, with no
/// dark node within 250 blocks. `column` is where the site starts, `[x, z]` in blocks. A chosen mound that does
/// not fit its site still keeps the stones away.
pub fn is_chosen(host: &mut dyn ServerHost, new: &NewChunk, column: [i32; 2]) -> bool {
    let Some(seed) = new.level.seed(host) else {
        return false;
    };
    if !rolls_mound(seed, new.chunk) {
        return false;
    }
    // Without a surface the step gives up, and says so.
    surface(host, column).is_none_or(|y| {
        let node = add(origin(column, y), NODE);
        !aura::is_nearby(host, node, DARK_RANGE, Some(NodeType::Dark))
    })
}

/// Builds the mound of a new chunk and its dark node; not called in a flat world. True if it made the node.
pub fn step(
    host: &mut dyn ServerHost,
    new: &NewChunk,
    column: [i32; 2],
    rng: &mut XorShift64,
) -> bool {
    let Some(surface) = surface(host, column) else {
        log::error!("no burial mound at {column:?}: its surface was not read");
        return false;
    };
    raise(host, new.level, column, surface, rng)
}

/// Builds a mound and its dark node if the site fits. True if it made the node.
fn raise(
    host: &mut dyn ServerHost,
    level: LevelRef,
    column: [i32; 2],
    surface: i32,
    rng: &mut XorShift64,
) -> bool {
    let fits = site_is_valid(
        |pos| level.block(host, pos).map(|block| here(&block.id(host))),
        column,
        surface,
    );
    let origin = origin(column, surface);
    if !fits || !build(host, level, origin) {
        return false;
    }
    let middle = add(origin, NODE).map(|c| f64::from(c) + 0.5);
    aura::add_node(host, node_level(rng), NodeType::Dark, middle).is_some()
}

fn node_level(rng: &mut XorShift64) -> i32 {
    400 + rng.below(200) as i32
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

/// The template's low corner.
fn origin([x, z]: [i32; 2], surface: i32) -> [i32; 3] {
    [x, surface - DEPTH, z]
}

/// The y over the highest block of a column that stops movement or is a fluid, leaves too.
fn surface(host: &dyn ServerHost, [x, z]: [i32; 2]) -> Option<i32> {
    let heights = host.surface_heights(host.dimension(), &[(x, z)], Heightmap::MotionBlocking);
    heights.ok()?.first().copied()?
}

/// `Chunk#getRandomWithSeed`, then `nextInt(100) == 0`.
fn rolls_mound(seed: i64, [x, z]: [i32; 2]) -> bool {
    // The original multiplies these in 32 bits, but for the factor of z squared.
    let chunk = i64::from(x.wrapping_mul(x).wrapping_mul(4_987_142))
        .wrapping_add(i64::from(x.wrapping_mul(5_947_611)))
        .wrapping_add(i64::from(z.wrapping_mul(z)).wrapping_mul(4_392_871))
        .wrapping_add(i64::from(z.wrapping_mul(389_711)));
    java_first_int(seed.wrapping_add(chunk) ^ SALT, CHANCE) == 0
}

/// The first `nextInt(bound)` of a `java.util.Random` with this seed. `bound` is no power of two, which Java
/// treats apart.
fn java_first_int(seed: i64, bound: i32) -> i32 {
    const MULTIPLIER: u64 = 0x5_DEEC_E66D;
    const MASK: u64 = (1 << 48) - 1;
    let mut state = (seed as u64 ^ MULTIPLIER) & MASK;
    loop {
        state = state.wrapping_mul(MULTIPLIER).wrapping_add(0xB) & MASK;
        let bits = (state >> 17) as i32;
        let value = bits % bound;
        // The last, incomplete run of values would favour the low ones.
        if (bits - value).checked_add(bound - 1).is_some() {
            return value;
        }
    }
}

/// What the site check tells apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Here {
    Air,
    Ground,
    /// A snow layer or tall grass, which may lie on the ground.
    Cover,
    Other,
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

/// Whether the ground is even enough: at the centre and the corners at most 2 blocks up from the surface of the
/// mound's column to air, over ground or a covered one. `block` is None where nothing can be read.
fn site_is_valid(block: impl Fn([i32; 3]) -> Option<Here>, [x, z]: [i32; 2], surface: i32) -> bool {
    SITE_POINTS.iter().all(|[dx, dz]| {
        let at = |y| block([x + dx, y, z + dz]);
        let Some(air) = (surface..=surface + 2).find(|y| at(*y) == Some(Here::Air)) else {
            return false;
        };
        match at(air - 1) {
            Some(Here::Ground) => true,
            Some(Here::Cover) => at(air - 2) == Some(Here::Ground),
            _ => false,
        }
    })
}

/// Places the template with its low corner at `origin`, as `/place template` does. False if there is none.
fn build(host: &mut dyn ServerHost, level: LevelRef, origin: [i32; 3]) -> bool {
    let template = host.structure_template(
        TEMPLATE,
        origin,
        StructureRotation::None,
        StructureMirror::None,
    );
    let Some(template) = template else {
        log::error!("no burial mound at {origin:?}: the template {TEMPLATE} was not read");
        return false;
    };
    // Shapes wait until all blocks are there: a ladder may come before its wall.
    let quiet = BlockUpdateFlags::CLIENTS
        | BlockUpdateFlags::KNOWN_SHAPE
        | BlockUpdateFlags::SUPPRESS_DROPS;
    let mut touched = BTreeSet::new();
    for block in template.blocks {
        let pos = block.pos;
        if let Err(error) = level.set_block(host, pos, block.state, quiet) {
            log::error!("the mound's block at {pos:?} was not placed: {error:?}");
            continue;
        }
        touched.extend(with_neighbours(pos));
        if let Some(data) = block.nbt {
            let filled = host
                .block_entity(level, pos)
                .map(|entity| entity.merge_data(host, data));
            if !matches!(filled, Some(Ok(true))) {
                log::error!("the mound's block at {pos:?} was not filled: {filled:?}");
            }
        }
    }
    // Stairs and bars join, and what lost its ground around the mound goes.
    let shaping = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::SUPPRESS_DROPS;
    for pos in touched {
        let Some(shaped) = level.update_from_neighbour_shapes(host, pos) else {
            continue;
        };
        if level.block_state(host, pos) != Some(shaped)
            && let Err(error) = level.set_block(host, pos, shaped, shaping)
        {
            log::error!("the block at {pos:?} by a mound was not shaped: {error:?}");
        }
    }
    true
}

/// A position and the six around it.
fn with_neighbours(pos: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    let around = (0..3).flat_map(move |axis| {
        [-1, 1].map(|by| {
            let mut next = pos;
            next[axis] += by;
            next
        })
    });
    std::iter::once(pos).chain(around)
}

/// The feature, with the blocks it tells apart.
struct Mound([(BlockKey, Here); KINDS.len()]);

impl Mound {
    fn here(&self, world: &mut dyn FeatureContext, pos: [i32; 3]) -> Option<Here> {
        // Reading outside the region would end the feature.
        if !world.ensure_can_write(pos) {
            return None;
        }
        let state = world.block(pos)?;
        if world.is_air(state) {
            return Some(Here::Air);
        }
        let block = state.block();
        let known = self.0.iter().find(|(known, _)| *known == block);
        Some(known.map_or(Here::Other, |(_, here)| *here))
    }
}

impl FeatureType for Mound {
    /// `origin` is the low corner's column at the surface, as [`step`] finds it.
    fn place(
        &self,
        world: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let [x, surface, z] = origin;
        let ground = RefCell::new(&mut *world);
        let block = |pos| self.here(&mut **ground.borrow_mut(), pos);
        if !site_is_valid(block, [x, z], surface) {
            return Ok(false);
        }
        let Some(dimension) = world.dimension().map(str::to_string) else {
            log::warn!("the burial mound at {origin:?} is in no known dimension");
            return Ok(false);
        };
        let seed = world.random().next_long() as u64;
        wanted().push(Wanted {
            dimension,
            start: origin,
            seed,
        });
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_chunk_of_a_mound_goes_unasked() {
        assert!(REACH.windows(2).all(|pair| pair[1] - pair[0] <= 16));
        assert_eq!((REACH[0], REACH[2]), (-1, 19));
    }

    #[test]
    fn the_feature_is_ours() {
        let feature: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../content/data/thaumrust_3/worldgen/feature/burial_mound.json"
        ))
        .unwrap();
        assert_eq!(feature["type"], "thaumrust_3:burial_mound");
    }

    #[test]
    fn the_roll_is_javas() {
        // The first `new Random(seed).nextInt(100)`.
        assert_eq!(java_first_int(42, 100), 30);
        assert_eq!(java_first_int(0, 100), 60);
    }

    #[test]
    fn one_chunk_in_a_hundred_rolls_a_mound_the_same_each_time() {
        let mounds = |seed| -> Vec<[i32; 2]> {
            (-100..100)
                .flat_map(|x| (-100..100).map(move |z| [x, z]))
                .filter(|chunk| rolls_mound(seed, *chunk))
                .collect()
        };
        let first = mounds(1234);
        assert!((300..500).contains(&first.len()), "{}", first.len());
        assert_eq!(first, mounds(1234));
        assert_ne!(first, mounds(1235));
    }

    #[test]
    fn the_node_has_400_to_599_vis_in_the_middle() {
        let mut rng = XorShift64::new(5);
        let levels: BTreeSet<i32> = (0..10_000).map(|_| node_level(&mut rng)).collect();
        assert_eq!(levels.first(), Some(&400));
        assert_eq!(levels.last(), Some(&599));
        // 9 below the surface, and the node 8 above that.
        assert_eq!(add(origin([100, -20], 70), NODE), [109, 69, -11]);
    }

    /// Ground up to below y 64, but for one column with these blocks from y 62 up and air over them.
    fn site(column: [i32; 2], blocks: &[Here]) -> bool {
        site_is_valid(
            |[x, y, z]| {
                Some(if [x, z] == column && y >= 62 {
                    *blocks.get((y - 62) as usize).unwrap_or(&Here::Air)
                } else if y < 64 {
                    Here::Ground
                } else {
                    Here::Air
                })
            },
            [0, 0],
            64,
        )
    }

    #[test]
    fn the_centre_and_the_corners_must_be_even_ground() {
        use Here::{Air, Cover, Ground, Other};
        for column in [[9, 9], [0, 0], [18, 0], [0, 18], [18, 18]] {
            assert!(site(column, &[Ground, Ground]));
            assert!(site(column, &[Ground, Ground, Ground, Ground]));
            assert!(site(column, &[Ground, Ground, Cover]));
            assert!(site(column, &[Ground, Cover]));
            // Three up to air, a hole, something else on top, and cover on no ground.
            assert!(!site(column, &[Ground; 5]));
            assert!(!site(column, &[Ground, Air]));
            assert!(!site(column, &[Ground, Other]));
            assert!(!site(column, &[Ground, Ground, Other]));
            assert!(!site(column, &[Other, Cover]));
            assert!(!site(column, &[Ground, Cover, Cover]));
        }
        // Nobody looks elsewhere.
        assert!(site([5, 5], &[Other; 9]));
        // What cannot be read is no ground.
        assert!(!site_is_valid(|_| None, [0, 0], 64));
    }

    #[test]
    fn todays_blocks_are_told_apart() {
        for id in ["stone", "grass_block", "dirt", "granite", "podzol"] {
            assert_eq!(here(&format!("minecraft:{id}")), Here::Ground);
        }
        for id in ["snow", "short_grass", "fern"] {
            assert_eq!(here(&format!("minecraft:{id}")), Here::Cover);
        }
        // The full block of snow is no layer, and sand no ground.
        for id in ["snow_block", "sand", "water", "oak_leaves"] {
            assert_eq!(here(&format!("minecraft:{id}")), Here::Other);
        }
    }
}
