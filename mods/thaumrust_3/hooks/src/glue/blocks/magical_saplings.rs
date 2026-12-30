//! Greatwood and silverwood saplings in the game: where they stand, when they fall off, and the trees they become.
//!
//! [`grow_greatwood`] and [`grow_silverwood`] are the growth alone, without chance or light: the elemental hoe calls
//! them too. A random tick can neither drop a block nor reach the aura, so it only queues: the level's tick acts.

use std::sync::{Mutex, OnceLock};

use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::aura::node::NodeType;
use tc::magical_flowers::stays;
use tc::magical_saplings::{
    SOILS, Sapling, bright_enough, node_level, node_place, silverwood_cost,
};
use tc::magical_trees::{GREATWOOD_LEAVES, GREATWOOD_LOG, SILVERWOOD_LEAVES, SILVERWOOD_LOG};
use tc::worldgen::tree_shape::{Here, LogAxis, Tree, grow};

use super::held::{self, Queue};
use super::{magical_flowers, magical_trees};
use crate::glue::aura;

/// The blocks a tree looks at and is made of.
struct Blocks {
    saplings: [BlockKey; 2],
    air: [BlockKey; 3],
    /// Grass and dirt: farmland carries a sapling, but no tree.
    tree_soil: [BlockKey; 2],
    logs: [BlockKey; 2],
    leaves: [BlockKey; 2],
}

static BLOCKS: OnceLock<Blocks> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
enum Due {
    /// Its soil or its light is gone.
    Falls,
    /// The random tick's roll was lucky.
    Grows,
}

/// What the random ticks left for the level's tick.
static DUE: Mutex<Queue<(Sapling, Due)>> = Mutex::new(Queue::new());

pub fn register(r: &mut dyn Registrar) {
    let saplings = Sapling::ALL.map(|sapling| r.block_key(sapling.id()));
    for (block, sapling) in saplings.into_iter().zip(Sapling::ALL) {
        let soils = SOILS.map(|soil| r.block_key(soil));
        r.block_part(block, Plant { sapling, soils });
    }
    let _ = BLOCKS.set(Blocks {
        saplings,
        air: ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"]
            .map(|id| r.block_key(id)),
        tree_soil: ["minecraft:grass_block", "minecraft:dirt"].map(|id| r.block_key(id)),
        logs: [GREATWOOD_LOG, SILVERWOOD_LOG].map(|id| r.block_key(id)),
        leaves: [GREATWOOD_LEAVES, SILVERWOOD_LEAVES].map(|id| r.block_key(id)),
    });
}

/// `server_stopped`, for the flowers and the trees too.
pub fn stopped() {
    held::lock(&DUE).clear();
    magical_flowers::stopped();
    magical_trees::stopped();
}

/// `level_tick_post` on a server: what the random ticks of this level found.
pub fn tick(host: &mut dyn ServerHost) {
    // The aura is that of the level the host is in, so the other levels' wait for their own tick.
    let (Some(level), Some(blocks)) = (host.level(host.dimension()), BLOCKS.get()) else {
        return;
    };
    for (pos, (sapling, due)) in held::take(host, level, &DUE) {
        if level.block(host, pos) != Some(blocks.saplings[sapling as usize]) {
            continue;
        }
        match due {
            Due::Falls => {
                if let Err(error) = level.destroy_block(host, pos, true, None, false) {
                    log::warn!("the sapling at {pos:?} did not fall off: {error:?}");
                }
            }
            Due::Grows if lit(host, level, pos) => {
                match sapling {
                    Sapling::Greatwood => grow_greatwood(host, level, pos),
                    Sapling::Silverwood => grow_silverwood(host, level, pos),
                };
            }
            Due::Grows => {}
        }
    }
}

/// Whether the light above a sapling is enough at this hour.
fn lit(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    let above = [x, y + 1, z];
    let light = |layer| level.brightness(host, layer, above).unwrap_or(0);
    let darken = level.get_sky_darken(host).unwrap_or(0);
    bright_enough(light(LightLayer::Block), light(LightLayer::Sky), darken)
}

/// Makes the sapling at `pos` a greatwood, never one with spiders. False, and nothing changed, where it does not fit.
pub fn grow_greatwood(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(tree) =
        rng(host, level).and_then(|mut rng| shape(host, level, Sapling::Greatwood, pos, &mut rng))
    else {
        return false;
    };
    build(host, level, Sapling::Greatwood, tree);
    true
}

/// Makes the sapling at `pos` a silverwood with a pure node, paid for by the nodes around it. False, and nothing
/// changed or paid, where it does not fit or they have too little. `level` is the one the host is in.
pub fn grow_silverwood(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(mut rng) = rng(host, level) else {
        return false;
    };
    let node = node_level(&mut rng);
    let cost = silverwood_cost(node);
    let corner = pos.map(f64::from);
    if !aura::draw_vis(host, corner, cost, false) {
        return false;
    }
    let Some(tree) = shape(host, level, Sapling::Silverwood, pos, &mut rng) else {
        return false;
    };
    build(host, level, Sapling::Silverwood, tree);
    if aura::draw_vis(host, corner, cost, true) {
        aura::add_node(host, node, NodeType::Pure, node_place(pos));
    }
    true
}

/// A generator for one tree, seeded by the level's.
fn rng(host: &mut dyn ServerHost, level: LevelRef) -> Option<XorShift64> {
    let seed = level.with_random(host, |random| random.next_long())?;
    Some(XorShift64::new(seed as u64))
}

/// The tree that fits at `pos`, where the sapling itself is not in the way.
fn shape(
    host: &dyn Host,
    level: LevelRef,
    sapling: Sapling,
    pos: [i32; 3],
    rng: &mut XorShift64,
) -> Option<Tree> {
    let blocks = BLOCKS.get()?;
    grow(sapling.shape(), rng.next_u64(), pos, |at| {
        if at == pos {
            return Here::Free;
        }
        match level.block(host, at) {
            Some(block) if blocks.air.contains(&block) => Here::Free,
            Some(block) if blocks.leaves.contains(&block) => Here::Leaves,
            Some(block) if blocks.logs.contains(&block) => Here::Log,
            Some(block) if blocks.tree_soil.contains(&block) => Here::Soil,
            _ => Here::Other,
        }
    })
}

fn build(host: &mut dyn ServerHost, level: LevelRef, sapling: Sapling, tree: Tree) {
    let (log, leaf) = match sapling {
        Sapling::Greatwood => (GREATWOOD_LOG, GREATWOOD_LEAVES),
        Sapling::Silverwood => (SILVERWOOD_LOG, SILVERWOOD_LEAVES),
    };
    let logs = [LogAxis::X, LogAxis::Y, LogAxis::Z].map(|axis| {
        let name = match axis {
            LogAxis::X => "x",
            LogAxis::Y => "y",
            LogAxis::Z => "z",
        };
        host.block_state_id(&format!("{log}[axis={name}]"))
    });
    for (at, axis) in tree.logs {
        put(host, level, at, logs[axis as usize]);
    }
    let leaves = host.block_state_id(leaf);
    for at in tree.leaves {
        put(host, level, at, leaves);
    }
}

fn put(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], state: Option<BlockState>) {
    let Some(state) = state else {
        log::error!("a tree's block for {at:?} is not registered");
        return;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if let Err(error) = level.set_block(host, at, state, flags) {
        log::warn!("a tree has no block at {at:?}: {error:?}");
    }
}

struct Plant {
    sapling: Sapling,
    soils: [BlockKey; 3],
}

impl Plant {
    /// Whether the block under `pos` is its soil; `None` where it is not loaded.
    fn on_soil(&self, level: &(impl LevelHost + ?Sized), [x, y, z]: [i32; 3]) -> Option<bool> {
        let below = [x, y - 1, z];
        if !level.is_loaded(below) {
            return None;
        }
        Some(self.soils.contains(&level.block_state(below)?.block()))
    }

    /// Whether the one at `pos` has lost its soil or its light. Here the hour does not count.
    fn withers(&self, level: &(impl LevelHost + ?Sized), pos: [i32; 3]) -> bool {
        self.on_soil(level, pos).is_some_and(|on_soil| {
            let light = level.raw_brightness(pos, 0);
            !stays(on_soil, light, level.can_see_sky(pos) != Some(false))
        })
    }
}

#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn may_place_on(&self, _: &dyn LevelHost, event: &mut MayPlaceOnEvent) -> Option<bool> {
        Some(self.soils.contains(&event.ground.block()))
    }

    fn may_place_on_v2(&self, _: &dyn WorldgenHost, event: &mut MayPlaceOnV2Event) -> Option<bool> {
        Some(self.soils.contains(&event.ground.block()))
    }

    /// Planting asks only for the soil, on both sides.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = event.pos;
        self.on_soil(level, [x, y, z])
    }

    /// Air makes the game break the sapling with its drops.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = event.pos;
        // Asked before it is in the world too: `can_survive` answers for that.
        let placed = level.block_state([x, y, z])?;
        if placed.block() != event.state.block() || !self.withers(level, [x, y, z]) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }

    /// Always cancelled: the oak sapling it is made from would grow an oak.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        let odds = self.sapling.growth_odds();
        let found = if self.withers(level, [x, y, z]) {
            Due::Falls
        } else if level.with_random(|random| random.next_int_bound(odds)) == Some(Ok(0)) {
            Due::Grows
        } else {
            return Flow::Cancel;
        };
        let dimension = event.dimension.key().id();
        held::lock(&DUE).push(dimension, [x, y, z], (self.sapling, found));
        Flow::Cancel
    }

    /// The oak's bone meal does nothing here, and none is used up.
    fn is_valid_bonemeal_target(
        &self,
        _: LevelSide,
        _: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sapling_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&DUE, || (Sapling::Greatwood, Due::Falls));
    }
}
