//! The infused stones in the world: vis traded with aura nodes, experience, colours and sparkles.

use std::sync::{Mutex, PoisonError};

use super::held::{self, Queue};
use crate::glue::aura;
use crate::glue::client::particle_light;
use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::aura::node::NodeChange;
use tc::infused_stone::{Beside, Kind, SIDES, SPARKLES, TICK_ODDS, Trade, experience, trade};
use tc::worldgen::biomes::biome_info;

const STONE: &str = "minecraft:stone";
const FORTUNE: &str = "minecraft:fortune";

/// The stones whose random tick has hit. A random tick has no host that reaches the nodes, so they trade at
/// the end of the level's tick.
static DUE: Mutex<Queue<()>> = Mutex::new(Queue::new());

/// The drops hook may not draw from the level's random numbers.
static RANDOM: Mutex<XorShift64> = Mutex::new(XorShift64::new(0x1F_5ED5));

pub fn register(r: &mut dyn Registrar) {
    for kind in Kind::ALL {
        let block = r.block_key(kind.block());
        r.block_part(block, Stone(kind));
    }
}

/// `register_block_tint_sources`: the colour of the overlay in the world.
pub fn tints(sources: &mut dyn BlockTintSources) {
    for kind in Kind::ALL {
        let tint = VanillaTint::Constant(kind.color()).into();
        sources.register(vec![tint], vec![kind.block().into()]);
    }
}

struct Stone(Kind);

#[mod_api::horizon_part]
impl BlockPart for Stone {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let hit = level.with_random(|random| random.next_int_bound(TICK_ODDS) == Ok(0));
        if hit == Some(true) {
            let BlockPos { x, y, z } = event.pos;
            held::lock(&DUE).push(event.dimension.key().id(), [x, y, z], ());
        }
        Flow::Continue
    }

    fn add_hit_effects(&self, host: &mut dyn ClientHost, event: &mut AddHitEffectsEvent<'_>) {
        if let Some(color) = self.0.sparkle() {
            let BlockPos { x, y, z } = event.pos;
            particle_light::infused_stone_sparkle(host, [x, y, z], color, SPARKLES);
        }
    }
}

/// `level_tick_post` on a server, before the nodes' own tick: the trades of this level's stones.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    for (pos, ()) in held::take(host, level, &DUE) {
        deal(host, level, pos);
    }
}

/// `server_stopped`.
pub fn stopped() {
    held::lock(&DUE).clear();
}

fn deal(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    // An earlier trade of this tick may have changed the stone.
    let Beside::Infused(kind) = look(host, level, pos) else {
        return;
    };
    let centre = pos.map(|at| f64::from(at) + 0.5);
    let nodes: Vec<_> = aura::within_base(host, centre)
        .into_iter()
        .filter_map(|key| aura::node(host, key))
        .map(|node| (node.key, node.level, node.base))
        .collect();
    if nodes.is_empty() {
        return;
    }
    let beside = SIDES.map(|side| look(host, level, add(pos, side)));
    let biome = level.biome_at(host, pos).unwrap_or_default();
    let biome = biome_info(&biome).element();
    let made = level.with_random(host, |random| {
        trade(kind, &nodes, beside, biome, |bound| {
            random.next_int_bound(bound).unwrap_or(0)
        })
    });
    let Some(Some(Trade {
        node,
        vis,
        at,
        becomes,
    })) = made
    else {
        return;
    };
    let Some(state) = host.block_state_id(becomes.block()) else {
        return;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if level.set_block(host, add(pos, at), state, flags) == Ok(true) {
        aura::change(host, node, &NodeChange::level(vis));
    }
}

fn look(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Beside {
    let Some(block) = level.block(host, pos) else {
        return Beside::Other;
    };
    let id = block.id(host);
    if id == STONE {
        return Beside::Stone;
    }
    Kind::of_block(&id).map_or(Beside::Other, Beside::Infused)
}

fn add(pos: [i32; 3], step: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| pos[i] + step[i])
}

/// `block_drops`: the experience, here because the engine takes away a part's own for silk touch. The original
/// gives it whenever the block drops, also to an explosion.
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if level
        .state_block(event.state)
        .and_then(Kind::of_block)
        .is_none()
    {
        return;
    }
    // A player's break always gives a shard, unless the tool was wrong.
    if event.breaker.is_some() && event.drops.is_empty() {
        return;
    }
    let enchantments = event.tool.map(ItemStack::enchantments).unwrap_or_default();
    let fortune = enchantments.iter().find(|(id, _)| id == FORTUNE);
    let fortune = fortune.map_or(0, |(_, level)| *level);
    let mut random = RANDOM.lock().unwrap_or_else(PoisonError::into_inner);
    event.experience = experience(fortune, |bound| random.below(bound as u64) as i32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stone_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&DUE, || ());
    }
}
