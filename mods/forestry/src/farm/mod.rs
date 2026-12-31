//! Farming: the multiblock farm and the 1.4.7 planters and harvesters.

pub mod controller;
pub mod logic;
pub mod old;
mod templates;

use rekkit_core::inventory::ItemStack as Held;
use serde::{Deserialize, Serialize};

pub type Pos = [i32; 3];

pub const HUMUS: &str = "forestry:soil_humus";
pub const BOG: &str = "forestry:soil_bog_earth";
pub const PEAT: &str = "forestry:peat";
pub const RUBBER_WOOD: &str = "inrustrialcraft_2:rubber_wood";
pub const RUBBER_SAPLING: &str = "inrustrialcraft_2:rubber_tree_sapling";
pub const RESIN: &str = "inrustrialcraft_2:sticky_resin";
const DIRT: &str = "minecraft:dirt";
const WATER: &str = "minecraft:water";
const FARMLAND: &str = "minecraft:farmland";

/// What farming needs of the world.
pub trait World {
    fn block(&self, at: Pos) -> String;
    fn property(&self, at: Pos, key: &str) -> Option<String>;
    fn tagged(&self, at: Pos, tag: &str) -> bool;
    fn item_tagged(&self, item: &str, tag: &str) -> bool;
    fn max_stack(&self, item: &str) -> u32;
    /// Whether nothing can break the block.
    fn unbreakable(&self, at: Pos) -> bool;
    fn set(&mut self, at: Pos, block: &str, properties: &[(&str, &str)]) -> bool;
    /// Takes the block away, as a tool would.
    fn destroy(&mut self, at: Pos);
    fn drops(&mut self, at: Pos) -> Vec<Held>;
    fn spawn(&mut self, at: Pos, stack: Held);
    /// The items lying in a box.
    fn loose(&self, low: Pos, high: Pos) -> Vec<(u64, Held)>;
    /// Takes a lying item up; false if it is gone.
    fn pick_up(&mut self, id: u64) -> bool;
    fn random(&mut self, below: u32) -> u32;
    fn top(&self) -> i32;
}

fn add([x, y, z]: Pos, [dx, dy, dz]: Pos) -> Pos {
    [x + dx, y + dy, z + dz]
}

fn air(world: &dyn World, at: Pos) -> bool {
    let block = world.block(at);
    matches!(
        block.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

/// Air, or what a placed block simply takes the place of.
fn open(world: &dyn World, at: Pos) -> bool {
    air(world, at) || world.tagged(at, "minecraft:replaceable")
}

fn wood(world: &dyn World, at: Pos) -> bool {
    world.tagged(at, "minecraft:logs") || world.block(at) == RUBBER_WOOD
}

fn water_source(world: &dyn World, at: Pos) -> bool {
    world.block(at) == WATER && world.property(at, "level").as_deref() == Some("0")
}

fn number(world: &dyn World, at: Pos, key: &str) -> i32 {
    let value = world.property(at, key);
    value.and_then(|value| value.parse().ok()).unwrap_or(0)
}

/// What a plant's item puts in the ground: the block and its properties.
fn sown(
    world: &dyn World,
    seed: &str,
) -> Option<(String, &'static [(&'static str, &'static str)])> {
    let block = match seed {
        "minecraft:wheat_seeds" => "minecraft:wheat",
        "minecraft:potato" => "minecraft:potatoes",
        "minecraft:carrot" => "minecraft:carrots",
        "minecraft:nether_wart" => "minecraft:nether_wart",
        "minecraft:pumpkin_seeds" => "minecraft:pumpkin_stem",
        "minecraft:melon_seeds" => "minecraft:melon_stem",
        "minecraft:brown_mushroom" => {
            return Some(("forestry:mushroom".into(), &[("kind", "brown")]));
        }
        "minecraft:red_mushroom" => return Some(("forestry:mushroom".into(), &[("kind", "red")])),
        _ if sapling(world, seed) => seed,
        _ => return None,
    };
    Some((block.to_string(), &[]))
}

fn sapling(world: &dyn World, item: &str) -> bool {
    world.item_tagged(item, "minecraft:saplings") || item == RUBBER_SAPLING
}

/// Whether a field crop stands ripe.
fn ripe(world: &dyn World, at: Pos) -> bool {
    let ripe = match world.block(at).as_str() {
        "minecraft:wheat" | "minecraft:potatoes" | "minecraft:carrots" => 7,
        "minecraft:nether_wart" => 3,
        "minecraft:cocoa" => 2,
        _ => return false,
    };
    number(world, at, "age") >= ripe
}

/// Rubber wood with resin in its hole, and what the hole is once it is tapped.
fn wet_hole(world: &dyn World, at: Pos) -> Option<String> {
    if world.block(at) != RUBBER_WOOD {
        return None;
    }
    let hole = world.property(at, "hole")?;
    Some(format!("dry_{}", hole.strip_prefix("wet_")?))
}

/// Bog earth that has ripened, or a placed block of peat.
fn peat(world: &dyn World, at: Pos) -> bool {
    match world.block(at).as_str() {
        BOG => number(world, at, "maturity") >= 3,
        "forestry:soil_peat" => true,
        _ => false,
    }
}

/// A plant ready to be taken.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crop {
    pub at: Pos,
    /// The block when it was found: another one is no longer this crop.
    pub block: String,
    /// It stays, back at its first stage (`CropBasicFruit`).
    pub replant: bool,
}

impl Crop {
    fn new(world: &dyn World, at: Pos) -> Self {
        Self {
            at,
            block: world.block(at),
            replant: false,
        }
    }

    /// What it gives; None if it is no longer there.
    pub fn harvest(&self, world: &mut dyn World) -> Option<Vec<Held>> {
        let at = self.at;
        if world.block(at) != self.block {
            return None;
        }
        if self.block == RUBBER_WOOD
            && let Some(dry) = wet_hole(world, at)
        {
            world.set(at, RUBBER_WOOD, &[("hole", &dry)]);
            return Some(vec![Held::new(RESIN, 1)]);
        }
        if self.block == BOG || self.block == "forestry:soil_peat" {
            let ripe = peat(world, at);
            return ripe.then(|| {
                world.set(at, DIRT, &[]);
                vec![Held::new(PEAT, 1)]
            });
        }
        let drops = world.drops(at);
        world.destroy(at);
        if self.replant {
            world.set(at, &self.block, &[]);
        }
        Some(drops)
    }
}

/// Puts what fits of `stack` in `slots`, full stacks first; what is left stays in it.
pub fn stow(slots: &mut [Option<Held>], stack: &mut Held) {
    for slot in slots.iter_mut().flatten() {
        if stack.count > 0 && slot.can_merge(stack) {
            let moved = stack
                .count
                .min(slot.max_stack_size.saturating_sub(slot.count));
            slot.count += moved;
            stack.count -= moved;
        }
    }
    if stack.count > 0
        && let Some(slot) = slots.iter_mut().find(|slot| slot.is_none())
    {
        *slot = Some(stack.clone());
        stack.count = 0;
    }
}

/// Uses one item of a slot up.
fn use_one(slot: &mut Option<Held>) {
    if let Some(stack) = slot {
        stack.count -= 1;
        if stack.count == 0 {
            *slot = None;
        }
    }
}
