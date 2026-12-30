//! The silverwoods of new chunks (`ThaumcraftWorldGenerator#generateSilverwood`, `WorldGenSilverwoodTrees`).
//!
//! The feature `silverwood_tree` grows one tree with its shimmerleaf wherever it is placed, by a new chunk or by
//! `/place`. A feature has no host to make the pure node with, so it notes the node and the level's next [`tick`]
//! adds it to the aura, which needs no loaded chunk. Whether a chunk gets a tree is decided before it in the placed
//! feature: by the placement `silverwood_chunk` (in `greatwood.rs`, one roll for both trees) and the biomes.

use std::cell::RefCell;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::magical_flowers::Flower;
use tc::magical_trees::{GREATWOOD_LEAVES, GREATWOOD_LOG, SILVERWOOD_LEAVES, SILVERWOOD_LOG};
use tc::worldgen::nodes::NewNode;
use tc::worldgen::silverwood::generate_silverwood;
use tc::worldgen::tree_shape::{Here, LogAxis};

use crate::glue::aura;

/// The nodes of the trees grown since the last tick, by dimension.
static GROWN: Mutex<Vec<(String, NewNode)>> = Mutex::new(Vec::new());

fn grown() -> MutexGuard<'static, Vec<(String, NewNode)>> {
    GROWN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    let grass = r.block_key("minecraft:grass_block");
    let blocks = Blocks {
        log: r.block_key(SILVERWOOD_LOG),
        leaves: r.block_key(SILVERWOOD_LEAVES),
        other_log: r.block_key(GREATWOOD_LOG),
        other_leaves: r.block_key(GREATWOOD_LEAVES),
        shimmerleaf: r.block_key(Flower::Shimmerleaf.id()),
        soil: [grass, r.block_key("minecraft:dirt")],
        flower_ground: [grass, r.block_key("minecraft:sand")],
    };
    r.register_feature_type("silverwood", Vec::new(), Silverwood(blocks));
}

/// `server_stopped`.
pub fn stopped() {
    grown().clear();
}

/// `level_tick_post` on a server: makes the pure nodes of the trees grown in this level.
pub fn tick(host: &mut dyn ServerHost) {
    let new = take(&mut grown(), host.dimension());
    for node in new {
        let middle = node.pos.map(|c| f64::from(c) + 0.5);
        if aura::add_node(host, i32::from(node.level), node.kind, middle).is_none() {
            log::error!("the silverwood's node at {:?} was not made", node.pos);
        }
    }
}

fn take(grown: &mut Vec<(String, NewNode)>, dimension: &str) -> Vec<NewNode> {
    grown
        .extract_if(.., |(at, _)| at == dimension)
        .map(|(_, node)| node)
        .collect()
}

struct Blocks {
    log: BlockKey,
    leaves: BlockKey,
    other_log: BlockKey,
    other_leaves: BlockKey,
    shimmerleaf: BlockKey,
    soil: [BlockKey; 2],
    flower_ground: [BlockKey; 2],
}

/// The block at a place the feature may reach: reading outside the region would end the feature.
fn state_at(world: &mut dyn FeatureContext, at: [i32; 3]) -> Option<BlockState> {
    if !world.ensure_can_write(at) {
        return None;
    }
    world.block(at)
}

impl Blocks {
    fn here(&self, world: &mut dyn FeatureContext, at: [i32; 3]) -> Here {
        let Some(state) = state_at(world, at) else {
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

    fn carries_flowers(&self, world: &mut dyn FeatureContext, at: [i32; 3]) -> bool {
        state_at(world, at).is_some_and(|state| self.flower_ground.contains(&state.block()))
    }
}

/// Puts a block, unless the feature may not write there.
fn put(world: &mut dyn FeatureContext, at: [i32; 3], state: BlockState) {
    if world.ensure_can_write(at) {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        world.set_block(at, state, flags);
    }
}

struct Silverwood(Blocks);

impl FeatureType for Silverwood {
    fn place(
        &self,
        world: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let blocks = &self.0;
        let mut rng = XorShift64::new(world.random().next_long() as u64);
        let ground = RefCell::new(&mut *world);
        let silverwood = generate_silverwood(
            &mut rng,
            origin,
            |at| blocks.here(&mut **ground.borrow_mut(), at),
            |at| blocks.carries_flowers(&mut **ground.borrow_mut(), at),
        );
        let Some(silverwood) = silverwood else {
            return Ok(false);
        };
        for (at, axis) in silverwood.tree.logs {
            let axis = match axis {
                LogAxis::X => "x",
                LogAxis::Y => "y",
                LogAxis::Z => "z",
            };
            let log = world.state_with(blocks.log, &[("axis", axis)]);
            put(world, at, log);
        }
        let leaves = world.state(blocks.leaves);
        for at in silverwood.tree.leaves {
            put(world, at, leaves);
        }
        let flower = world.state(blocks.shimmerleaf);
        for at in silverwood.shimmerleaf {
            put(world, at, flower);
        }
        match world.dimension().map(str::to_string) {
            Some(dimension) => grown().push((dimension, silverwood.node)),
            None => log::warn!("the silverwood at {origin:?} is in no known dimension"),
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use tc::aura::node::NodeType;
    use tc::worldgen::biomes::trees_generate;

    macro_rules! data {
        ($path:literal) => {
            serde_json::from_str::<Value>(include_str!(concat!(
                "../../../../content/data/thaumrust_3/",
                $path
            )))
            .unwrap()
        };
    }

    fn placements(placed: &Value) -> Vec<&str> {
        let all = placed["placement"].as_array().unwrap();
        all.iter().map(|p| p["type"].as_str().unwrap()).collect()
    }

    #[test]
    fn a_node_waits_for_the_tick_of_its_own_level() {
        let node = |x| NewNode {
            pos: [x, 65, 0],
            level: 200,
            kind: NodeType::Pure,
            totem: None,
        };
        let mut grown = vec![
            ("minecraft:overworld".to_string(), node(1)),
            ("othermod:moon".to_string(), node(2)),
            ("minecraft:overworld".to_string(), node(3)),
        ];
        assert_eq!(take(&mut grown, "minecraft:the_nether"), []);
        assert_eq!(take(&mut grown, "minecraft:overworld"), [node(1), node(3)]);
        assert_eq!(take(&mut grown, "minecraft:overworld"), []);
        assert_eq!(grown, [("othermod:moon".to_string(), node(2))]);
    }

    /// The roll itself, 1 in 100 and none in a flat world, is tested in `greatwood.rs`.
    #[test]
    fn a_chunk_gets_one_by_the_shared_roll_in_the_biomes_with_the_flag() {
        let feature = data!("worldgen/feature/silverwood_tree.json");
        assert_eq!(feature["type"], "thaumrust_3:silverwood");
        let placed = data!("worldgen/placed_feature/silverwood_tree.json");
        assert_eq!(placed["feature"], "thaumrust_3:silverwood_tree");
        let expected = [
            "thaumrust_3:silverwood_chunk",
            "minecraft:in_square",
            "minecraft:heightmap",
            "minecraft:biome",
        ];
        assert_eq!(placements(&placed), expected);
        let added = data!("neoforge/biome_modifier/silverwood_tree.json");
        assert_eq!(added["features"][0], "thaumrust_3:silverwood_tree");
        // `generateGreatwood` asks for the silverwood's flag, so the biomes are the same.
        let greatwood = data!("neoforge/biome_modifier/greatwood_tree.json");
        assert_eq!(added["biomes"], greatwood["biomes"]);
        let biomes = added["biomes"].as_array().unwrap();
        assert!(!biomes.is_empty());
        assert!(biomes.iter().all(|id| trees_generate(id.as_str().unwrap())));
    }

    #[test]
    fn cinderpearl_grows_in_one_desert_chunk_in_30() {
        let placed = data!("worldgen/placed_feature/cinderpearl_patch.json");
        assert_eq!(placed["feature"], "thaumrust_3:magical_flower_patches");
        let steps = placed["placement"].as_array().unwrap();
        let step = |kind: &str| steps.iter().find(|step| step["type"] == kind).unwrap();
        assert!(
            steps
                .iter()
                .any(|step| step["type"] == "thaumrust_3:not_flat")
        );
        assert_eq!(step("minecraft:rarity_filter")["chance"], 30);
        assert!(placements(&placed).contains(&"minecraft:biome"));
        let added = data!("neoforge/biome_modifier/cinderpearl_patch.json");
        assert_eq!(added["biomes"], "minecraft:desert");
        assert_eq!(added["features"][0], "thaumrust_3:cinderpearl_patch");
    }
}
