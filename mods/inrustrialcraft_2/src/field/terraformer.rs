//! The terraformer and its blueprints (`TileEntityTerra`, `ItemTFBP*`).
//!
//! Block ids: the Java names blocks by obfuscated fields (`amq.X`). The ones marked `guess` are
//! not resolved in the repo (no Block class is decompiled); the rest follow from how the Java uses
//! them (snow layer, ice, sand, dirt, grass, water) or are the usual 1.4.7 block.

use super::World;
use crate::Stack;
use serde::{Deserialize, Serialize};

const AIR: &str = "minecraft:air";
const WATER: &str = "minecraft:water";
const SAND: &str = "minecraft:sand";
const DIRT: &str = "minecraft:dirt";
const GRASS: &str = "minecraft:grass_block";
const SNOW_LAYER: &str = "minecraft:snow";
const SNOW_BLOCK: &str = "minecraft:snow_block";
const ICE: &str = "minecraft:ice";
const FARMLAND: &str = "minecraft:farmland";
const WHEAT: &str = "minecraft:wheat";
const TALL_GRASS: &str = "minecraft:short_grass";
/// `amq.ah`, `amq.ag` (flowers): guess.
const YELLOW_FLOWER: &str = "minecraft:dandelion";
const RED_FLOWER: &str = "minecraft:poppy";
/// `amq.B`: a sapling (its `c` is the sapling's growth): guess.
const SAPLING: &str = "minecraft:oak_sapling";
const BROWN_MUSHROOM: &str = "minecraft:brown_mushroom";
const RED_MUSHROOM: &str = "minecraft:red_mushroom";
/// `amq.bd` is the pumpkin.
const PUMPKIN: &str = "minecraft:pumpkin";
const MYCELIUM: &str = "minecraft:mycelium";
/// `amq.bq`, `amq.br`: the mushroom bases. Guess.
const PODZOL: &str = "minecraft:podzol";
const COARSE_DIRT: &str = "minecraft:coarse_dirt";
/// `amq.M`: a log. The desertification sets alight logs and `amq.A` (planks).
const LOG: &str = "minecraft:oak_log";
const PLANKS: &str = "minecraft:oak_planks";
/// `amq.N`: leaves.
const LEAVES: &str = "minecraft:oak_leaves";
/// `amq.au`: fire. Desertification sets trees alight; irrigation puts the fire out.
const FIRE: &str = "minecraft:fire";
/// `amq.w` is stone (flatification list).
const STONE: &str = "minecraft:stone";
const GRAVEL: &str = "minecraft:gravel";
const RUBBER_SAPLING: &str = "inrustrialcraft_2:rubber_tree_sapling";
const RUBBER_LEAVES: &str = "inrustrialcraft_2:rubber_leaves";
const RUBBER_WOOD: &str = "inrustrialcraft_2:rubber_wood";
const MUSHROOM_BIOME: &str = "minecraft:mushroom_fields";

/// `ItemTFBPCultivation.plantIDs`, in the Java's order.
const PLANTS: [&str; 9] = [
    TALL_GRASS,
    YELLOW_FLOWER,
    RED_FLOWER,
    SAPLING,
    WHEAT,
    RED_MUSHROOM,
    BROWN_MUSHROOM,
    PUMPKIN,
    RUBBER_SAPLING,
];

/// `ItemTFBPFlatification.removeIDs`.
const REMOVE: [&str; 19] = [
    SNOW_LAYER,
    ICE,
    GRASS,
    STONE,
    GRAVEL,
    SAND,
    DIRT,
    LEAVES,
    LOG,
    TALL_GRASS,
    YELLOW_FLOWER,
    RED_FLOWER,
    SAPLING,
    WHEAT,
    RED_MUSHROOM,
    BROWN_MUSHROOM,
    PUMPKIN,
    RUBBER_LEAVES,
    RUBBER_SAPLING,
];

/// Failed attempts that widen the search, at most (`failedAttempts > 4`).
const MAX_FAILED: i32 = 4;
/// Ticks without work before the terraformer goes inactive (`inactiveTicks++ > 30`).
const IDLE_LIMIT: i32 = 30;
/// The Terra's buffer and input (`TileEntityTerra`: `super(1, 0, 100000, 512)`, tier 0).
pub const TERRA_CAPACITY: i32 = 100_000;
pub const TERRA_MAX_INPUT: i32 = 512;

/// A terraforming blueprint (`ITerraformingBP`). Six are in the outline's table; the seventh
/// the brief expected is not in the Java or the spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blueprint {
    Chilling,
    Cultivation,
    Desertification,
    Flatification,
    Irrigation,
    Mushroom,
}

impl Blueprint {
    pub fn from_id(item_id: &str) -> Option<Self> {
        match item_id {
            "inrustrialcraft_2:tfbp_chilling" => Some(Self::Chilling),
            "inrustrialcraft_2:tfbp_cultivation" => Some(Self::Cultivation),
            "inrustrialcraft_2:tfbp_desertification" => Some(Self::Desertification),
            "inrustrialcraft_2:tfbp_flatification" => Some(Self::Flatification),
            "inrustrialcraft_2:tfbp_irrigation" => Some(Self::Irrigation),
            "inrustrialcraft_2:tfbp_mushroom" => Some(Self::Mushroom),
            _ => None,
        }
    }

    /// `getConsume`: EU of a try that works.
    pub const fn consume(self) -> i32 {
        match self {
            Self::Chilling => 2000,
            Self::Cultivation | Self::Flatification => 4000,
            Self::Desertification => 2500,
            Self::Irrigation => 3000,
            Self::Mushroom => 8000,
        }
    }

    /// `getRange`: the half-width of the square a try looks in.
    pub const fn range(self) -> i32 {
        match self {
            Self::Chilling => 50,
            Self::Cultivation | Self::Desertification | Self::Flatification => 40,
            Self::Irrigation => 60,
            Self::Mushroom => 25,
        }
    }

    /// `terraform(world, x, z, yCoord)`: one try at a column, `y` being the terraformer's height.
    fn terraform(self, world: &mut dyn World, x: i32, z: i32, y: i32) -> bool {
        match self {
            Self::Chilling => chilling(world, x, z, y),
            Self::Cultivation => cultivation(world, x, z, y),
            Self::Desertification => desertification(world, x, z, y),
            Self::Flatification => flatification(world, x, z, y),
            Self::Irrigation => irrigation(world, x, z, y),
            Self::Mushroom => mushroom(world, x, z, y),
        }
    }
}

/// `TileEntityTerra.getFirstBlockFrom`: the first non-air block going down from `y`, or -1.
fn first_block_from(world: &dyn World, x: i32, z: i32, mut y: i32) -> i32 {
    while y > 0 {
        if world.block_id([x, y, z]) != AIR {
            return y;
        }
        y -= 1;
    }
    -1
}

/// `TileEntityTerra.getFirstSolidBlockFrom`: the first solid block going down from `y`, or -1.
fn first_solid_from(world: &dyn World, x: i32, z: i32, mut y: i32) -> i32 {
    while y > 0 {
        if world.is_solid([x, y, z]) {
            return y;
        }
        y -= 1;
    }
    -1
}

fn is_id(world: &dyn World, at: [i32; 3], id: &str) -> bool {
    world.block_id(at) == id
}

/// `TileEntityTerra.switchGround`: turns a run of `from` blocks into `to`. Upwards it looks above
/// `y` for the top of the run; downwards it skips `to` blocks and turns the first `from` it finds.
fn switch_ground(
    world: &mut dyn World,
    from: &str,
    to: &str,
    x: i32,
    mut y: i32,
    z: i32,
    upwards: bool,
) -> bool {
    if upwards {
        y += 1;
        let saved = y;
        loop {
            let below = [x, y - 1, z];
            if !is_id(world, below, from) {
                if saved == y {
                    return false;
                }
                world.set_block([x, y, z], to, 0);
                return true;
            }
            y -= 1;
        }
    }
    loop {
        if !is_id(world, [x, y, z], to) {
            if is_id(world, [x, y, z], from) {
                world.set_block([x, y, z], to, 0);
                return true;
            }
            return false;
        }
        y -= 1;
    }
}

/// `ItemTFBPChilling.terraform`: water turns to ice, ice on water freezes the water below, and a
/// grass-free top surrounded by snow becomes a snow block.
fn chilling(world: &mut dyn World, x: i32, z: i32, y0: i32) -> bool {
    let y = first_block_from(world, x, z, y0 + 10);
    if y == -1 {
        return false;
    }
    let id = world.block_id([x, y, z]).to_string();
    if id == WATER {
        world.set_block([x, y, z], ICE, 0);
        return true;
    }
    if id == ICE && is_id(world, [x, y - 1, z], WATER) {
        world.set_block([x, y - 1, z], ICE, 0);
        return true;
    }
    if id == SNOW_LAYER && surrounded_by_snow(world, x, y, z) {
        world.set_block([x, y, z], SNOW_BLOCK, 0);
        return true;
    }
    if world.can_place([x, y + 1, z], SNOW_LAYER) || id == ICE {
        world.set_block([x, y + 1, z], SNOW_LAYER, 0);
    }
    false
}

/// `isSurroundedBySnow`: all four sides at `y` are snow.
fn surrounded_by_snow(world: &mut dyn World, x: i32, y: i32, z: i32) -> bool {
    is_snow_here(world, x + 1, y, z)
        && is_snow_here(world, x - 1, y, z)
        && is_snow_here(world, x, y, z + 1)
        && is_snow_here(world, x, y, z - 1)
}

/// `isSnowHere`: the column's top from `y + 16`; snow or a snow block there is snow. Otherwise a
/// snow layer is put on it when it can take one.
fn is_snow_here(world: &mut dyn World, x: i32, y: i32, z: i32) -> bool {
    let top = first_block_from(world, x, z, y + 16);
    if y > top {
        return false;
    }
    let id = world.block_id([x, top, z]).to_string();
    if id == SNOW_LAYER || id == SNOW_BLOCK {
        return true;
    }
    if world.can_place([x, top + 1, z], SNOW_LAYER) || id == ICE {
        world.set_block([x, top + 1, z], SNOW_LAYER, 0);
    }
    false
}

/// `ItemTFBPCultivation.terraform`: sand under the surface turns to dirt, dirt to grass, and grass
/// grows a plant above it.
fn cultivation(world: &mut dyn World, x: i32, z: i32, y0: i32) -> bool {
    let y = first_solid_from(world, x, z, y0 + 10);
    if y == -1 {
        return false;
    }
    if switch_ground(world, SAND, DIRT, x, y, z, true) {
        return true;
    }
    if is_id(world, [x, y, z], DIRT) {
        world.set_block([x, y, z], GRASS, 0);
        return true;
    }
    is_id(world, [x, y, z], GRASS) && grow_plants_on(world, x, y + 1, z)
}

/// `growPlantsOn`: a free place (or a grass on a 1-in-4 roll) gets a random plant. Wheat lifts the
/// farmland under it.
fn grow_plants_on(world: &mut dyn World, x: i32, y: i32, z: i32) -> bool {
    let id = world.block_id([x, y, z]).to_string();
    if id != AIR && !(id == TALL_GRASS && world.random(4) == 0) {
        return false;
    }
    let plant = pick_random_plant(world);
    if plant == WHEAT {
        world.set_block([x, y - 1, z], FARMLAND, 0);
    }
    if plant == TALL_GRASS {
        world.set_block([x, y, z], plant, 1);
    } else {
        world.set_block([x, y, z], plant, 0);
    }
    true
}

/// `pickRandomPlantId`: the first plant whose 1-in-5 roll (`nextInt(5) <= 1`) passes; tall grass if none.
fn pick_random_plant(world: &mut dyn World) -> &'static str {
    for plant in PLANTS {
        if world.random(5) <= 1 {
            return plant;
        }
    }
    TALL_GRASS
}

/// `ItemTFBPDesertification.terraform`: a plant or leaves or water is cleared, a grass or dirt or
/// farmland top becomes sand, a tree may leave a dead bush, and ice or snow becomes water.
fn desertification(world: &mut dyn World, x: i32, z: i32, y0: i32) -> bool {
    let y = first_block_from(world, x, z, y0 + 10);
    if y == -1 {
        return false;
    }
    let turned = switch_ground(world, DIRT, SAND, x, y, z, false)
        || switch_ground(world, GRASS, SAND, x, y, z, false)
        || switch_ground(world, FARMLAND, SAND, x, y, z, false);
    if turned {
        switch_ground(world, DIRT, SAND, x, y, z, false);
        return true;
    }
    let id = world.block_id([x, y, z]).to_string();
    if id == WATER || id == LEAVES || id == SNOW_LAYER || id == RUBBER_LEAVES || is_plant(&id) {
        world.set_block([x, y, z], AIR, 0);
        return true;
    }
    if id != ICE && id != SNOW_BLOCK {
        let tree = id == PLANKS || id == LOG || id == RUBBER_WOOD;
        if tree && world.random(15) == 0 {
            world.set_block([x, y, z], FIRE, 0);
            return true;
        }
        return false;
    }
    world.set_block([x, y, z], WATER, 0);
    true
}

fn is_plant(id: &str) -> bool {
    PLANTS.contains(&id)
}

/// `ItemTFBPFlatification.terraform`: the surface is brought to the terraformer's height: below it,
/// dirt is laid; above it, listed blocks are cleared.
fn flatification(world: &mut dyn World, x: i32, z: i32, y0: i32) -> bool {
    let mut y = first_block_from(world, x, z, y0 + 20);
    if y == -1 {
        return false;
    }
    if is_id(world, [x, y, z], SNOW_LAYER) {
        y -= 1;
    }
    if y == y0 {
        false
    } else if y < y0 {
        world.set_block([x, y + 1, z], DIRT, 0);
        true
    } else {
        let id = world.block_id([x, y, z]).to_string();
        if REMOVE.contains(&id.as_str()) {
            world.set_block([x, y, z], AIR, 0);
            true
        } else {
            false
        }
    }
}

/// `ItemTFBPIrrigation.terraform`: rarely, it starts rain; saplings and rubber saplings grow, logs
/// grow leaves, wheat ripens, dead bushes are cleared, dirt turns to grass and grass spreads.
fn irrigation(world: &mut dyn World, x: i32, z: i32, y0: i32) -> bool {
    if world.random(48_000) == 0 {
        world.start_rain();
        return true;
    }
    let y = first_block_from(world, x, z, y0 + 10);
    if y == -1 {
        return false;
    }
    if switch_ground(world, SAND, DIRT, x, y, z, true) {
        switch_ground(world, SAND, DIRT, x, y, z, true);
        return true;
    }
    let at = [x, y, z];
    let id = world.block_id(at).to_string();
    if id != TALL_GRASS {
        if id == SAPLING || id == RUBBER_SAPLING {
            world.grow_sapling(at);
            return true;
        }
        if id == LOG {
            let meta = world.state(at);
            world.set_block([x, y + 1, z], LOG, meta);
            create_leaves(world, [x, y + 2, z], meta);
            create_leaves(world, [x + 1, y + 1, z], meta);
            create_leaves(world, [x - 1, y + 1, z], meta);
            create_leaves(world, [x, y + 1, z + 1], meta);
            create_leaves(world, [x, y + 1, z - 1], meta);
            return true;
        }
        if id == WHEAT {
            world.set_block(at, WHEAT, 7);
            return true;
        }
        if id == FIRE {
            world.set_block(at, AIR, 0);
            return true;
        }
        return false;
    }
    spread_grass(world, x + 1, y, z)
        || spread_grass(world, x - 1, y, z)
        || spread_grass(world, x, y, z + 1)
        || spread_grass(world, x, y, z - 1)
}

/// `createLeaves`: leaves go in an empty place.
fn create_leaves(world: &mut dyn World, at: [i32; 3], meta: i32) {
    if is_id(world, at, AIR) {
        world.set_block(at, LEAVES, meta);
    }
}

/// `spreadGrass`: half the time nothing; else the top of the column at `y` turns dirt to grass, or
/// puts tall grass on grass.
fn spread_grass(world: &mut dyn World, x: i32, y: i32, z: i32) -> bool {
    if world.random(2) == 1 {
        return false;
    }
    let y = first_block_from(world, x, z, y);
    let at = [x, y, z];
    if is_id(world, at, DIRT) {
        world.set_block(at, GRASS, 0);
        true
    } else if is_id(world, at, GRASS) {
        world.set_block([x, y + 1, z], TALL_GRASS, 1);
        true
    } else {
        false
    }
}

/// `ItemTFBPMushroom.terraform`: grows a mushroom with its dependency from the solid top.
fn mushroom(world: &mut dyn World, x: i32, z: i32, y0: i32) -> bool {
    let y = first_solid_from(world, x, z, y0 + 20);
    y != -1 && grow_with_dependency(world, x, y, z, PODZOL, BROWN_MUSHROOM)
}

/// `growBlockWithDependancy`: for `dependency` mycelium, it turns the first dirt or grass found
/// round the place into mycelium; for a mushroom, it looks for mycelium or a mushroom round it.
/// Then `id` grows: a mushroom on mycelium (or its base), or a huge mushroom on a mushroom base.
fn grow_with_dependency(
    world: &mut dyn World,
    x: i32,
    y: i32,
    z: i32,
    id: &str,
    dependency: &str,
) -> bool {
    for xm in [x - 1, x] {
        for zm in [z - 1, z] {
            let mut ym = y + 5;
            while ym > y - 2 {
                let at = [xm, ym, zm];
                let block = world.block_id(at).to_string();
                if dependency == MYCELIUM {
                    if block == MYCELIUM || block == PODZOL || block == COARSE_DIRT {
                        break;
                    }
                    if block == DIRT || block == GRASS {
                        world.set_block(at, MYCELIUM, 0);
                        world.set_biome(x, z, MUSHROOM_BIOME);
                        return true;
                    }
                } else {
                    if block == BROWN_MUSHROOM || block == RED_MUSHROOM {
                        break;
                    }
                    if block != AIR
                        && grow_with_dependency(world, xm, ym, zm, BROWN_MUSHROOM, MYCELIUM)
                    {
                        return true;
                    }
                }
                ym -= 1;
            }
        }
    }
    if id == BROWN_MUSHROOM {
        let base = world.block_id([x, y, z]).to_string();
        if base != MYCELIUM {
            if base != PODZOL && base != COARSE_DIRT {
                return false;
            }
            world.set_block([x, y, z], MYCELIUM, 0);
        }
        let above = world.block_id([x, y + 1, z]).to_string();
        if above != AIR && above != TALL_GRASS {
            return false;
        }
        let shroom = if world.random(2) == 1 {
            RED_MUSHROOM
        } else {
            BROWN_MUSHROOM
        };
        world.set_block([x, y + 1, z], shroom, 0);
        true
    } else if id == PODZOL {
        let base = world.block_id([x, y + 1, z]).to_string();
        if base != BROWN_MUSHROOM && base != RED_MUSHROOM {
            return false;
        }
        if !world.grow_mushroom([x, y + 1, z]) {
            return false;
        }
        for xm in [x - 1, x] {
            for zm in [z - 1, z] {
                let at = [xm, y + 1, zm];
                let shroom = world.block_id(at).to_string();
                if shroom == BROWN_MUSHROOM || shroom == RED_MUSHROOM {
                    world.set_block(at, AIR, 0);
                }
            }
        }
        true
    } else {
        false
    }
}

/// `TileEntityTerra`: works a square of the world with the blueprint in its slot. After a success
/// it works a tenth of the range round the last place; otherwise the range grows with the failures.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Terraformer {
    /// Slot 0: the blueprint.
    pub blueprint: Option<Stack>,
    /// `lastX/lastY/lastZ`: the place of the last success; none after a failure.
    pub last: Option<[i32; 3]>,
    /// `failedAttempts`.
    pub failed: i32,
    /// `inactiveTicks`.
    pub inactive: i32,
    pub active: bool,
}

impl Terraformer {
    /// `TileEntityTerra.tick`: when the blueprint's EU is in, makes one try. Returns whether it is
    /// active: it stays so for 30 ticks after the last work.
    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32) -> bool {
        let plan = self
            .blueprint
            .as_ref()
            .and_then(|stack| Blueprint::from_id(&stack.item_id))
            .filter(|plan| *energy >= plan.consume());
        let worked = match plan {
            Some(plan) => {
                self.attempt(world, pos, energy, plan);
                true
            }
            None => false,
        };
        if worked {
            self.inactive = 0;
            self.active = true;
        } else if self.active {
            let waited = self.inactive;
            self.inactive += 1;
            if waited > IDLE_LIMIT {
                self.active = false;
            }
        }
        self.active
    }

    /// One try, aimed as `TileEntityTerra.tick` aims it: the centre and the range come from the last
    /// success or from the terraformer, and each coordinate is jittered by two random draws.
    fn attempt(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32, plan: Blueprint) {
        let (cx, cz, range) = match self.last {
            Some([lx, _, lz]) => (lx, lz, plan.range() / 10),
            None => {
                self.failed = self.failed.min(MAX_FAILED);
                (pos[0], pos[2], plan.range() * (self.failed + 1) / 5)
            }
        };
        let x = jitter(world, cx, range);
        let z = jitter(world, cz, range);
        if plan.terraform(world, x, z, pos[1]) {
            *energy -= plan.consume();
            self.failed = 0;
            self.last = Some([x, pos[1], z]);
        } else {
            *energy -= plan.consume() / 10;
            self.failed += 1;
            self.last = None;
        }
    }
}

/// `x - nextInt(range + 1) + nextInt(range + 1)`.
fn jitter(world: &mut dyn World, centre: i32, range: i32) -> i32 {
    let span = (range + 1) as u32;
    let minus = world.random(span) as i32;
    centre - minus + world.random(span) as i32
}
