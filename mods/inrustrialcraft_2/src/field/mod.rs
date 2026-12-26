//! The field machines: the miner and pump, the teleporter and its frequency transmitter, the
//! tesla coil, the magnetizer and the terraformer. The rules are pure; the engine glue implements
//! [`World`] and keeps each machine's state in its saved data.

pub mod miner;
pub mod teleporter;
pub mod terraformer;

use crate::Stack;

/// A liquid block: water or lava, flowing or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liquid {
    Water,
    Lava,
}

/// A liquid at a place. `source` is meta 0 (a source block, not flowing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fluid {
    pub kind: Liquid,
    pub source: bool,
}

/// A living body or an item entity, as the machines see it (`lq`).
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub id: u64,
    pub pos: [f64; 3],
    pub kind: BodyKind,
    /// Is riding something (`entity.o != null`): the teleporter does not take it.
    pub has_rider: bool,
    /// Wears complete hazmat: the tesla coil does not shock it.
    pub hazmat: bool,
    /// What the engine adds to the feet on arrival (`user.W()`).
    pub height_offset: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BodyKind {
    /// A player (`EntityPlayer`): 1000, plus 100 times the fill of each inventory and armour stack.
    Player { stack_fills: Vec<f64> },
    /// An item entity (`px`): 100 times its fill (amount over max).
    Item { fill: f64 },
    /// Any other living body: its class weight (100 for animals, 2500 `qg`, 10000 `pp`, 500 `mi`,
    /// 0 otherwise), plus 100 times the fill of its held and worn stacks.
    Living {
        class_weight: i32,
        stack_fills: Vec<f64>,
    },
}

/// What the machines ask of and change in the world. Positions are block coordinates.
pub trait World {
    /// The block id at a place (`minecraft:air` for none). The glue loads the chunk if needed.
    fn block_id(&self, pos: [i32; 3]) -> String;
    /// The block's state number (`meta` of the Java).
    fn state(&self, pos: [i32; 3]) -> i32;
    fn set_block(&mut self, pos: [i32; 3], id: &str, state: i32);
    /// `Block#m`: below zero is unbreakable.
    fn hardness(&self, pos: [i32; 3]) -> f32;
    /// Whether the drill (an item id) harvests the block: `Block#canHarvest` and the drill's tool
    /// rules (`ItemElectricToolDrill#a(Block)`: rock and iron materials, plus its mineable list).
    fn can_drill(&self, pos: [i32; 3], drill: &str) -> bool;
    /// `ItemScanner.isValuable`: the glue asks the block tag `c:ores` (stone and deepslate ores).
    fn is_valuable(&self, pos: [i32; 3]) -> bool;
    /// `getBlockDropped` with a fortune level. Liquids and air have none.
    fn drops(&self, pos: [i32; 3], fortune: i32) -> Vec<Stack>;
    /// The fortune level of a drill (`EnchantmentHelper` on the stack).
    fn fortune(&self, drill: &Stack) -> i32;
    /// The liquid at a place, if any.
    fn liquid(&self, pos: [i32; 3]) -> Option<Fluid>;
    /// `World.s`: a solid block at a place.
    fn is_solid(&self, pos: [i32; 3]) -> bool;
    /// `Block#canPlaceBlockAt` for the block id at a place.
    fn can_place(&self, pos: [i32; 3], id: &str) -> bool;
    /// The block a block item places (`amq.p[item]`), if it is one.
    fn placeable_block(&self, item_id: &str) -> Option<String>;
    /// The lowest place of the world: the miner digs down to it.
    fn min_y(&self) -> i32;
    /// `IC2.getWorldHeight`: the first height above the world.
    fn max_y(&self) -> i32;
    /// Redstone power at a place (`isBlockGettingPowered`).
    fn powered(&self, pos: [i32; 3]) -> bool;
    /// A random number from 0 to `n - 1`.
    fn random(&mut self, n: u32) -> u32;
    /// Puts stacks out at a place (`StackUtil.distributeDrop`).
    fn drop_items(&mut self, pos: [i32; 3], items: Vec<Stack>);
    /// The bodies whose box overlaps the box from `min` to `max`.
    fn bodies_in(&self, min: [f64; 3], max: [f64; 3]) -> Vec<Body>;
    /// Hurts a body by `amount`.
    fn damage(&mut self, id: u64, amount: i32);
    /// Moves a body to a place, feet at `to`.
    fn move_body(&mut self, id: u64, to: [f64; 3]);
    /// A line of text to a player.
    fn chat(&mut self, id: u64, text: &str);
    /// The teleporter at a place, as a copy. None when the block is not one (id and state 0).
    fn teleporter(&self, pos: [i32; 3]) -> Option<teleporter::Teleporter>;
    fn set_teleporter(&mut self, pos: [i32; 3], teleporter: teleporter::Teleporter);
    /// The pump at a place, as a copy. None when the block is not one.
    fn pump(&self, pos: [i32; 3]) -> Option<miner::Pump>;
    fn set_pump(&mut self, pos: [i32; 3], pump: miner::Pump);
    /// The energy a storage block at `pos` gives a teleporter at `teleporter`: none when it is not
    /// a storage that takes part (`isTeleporterCompatible` on that side).
    fn energy_source(&self, pos: [i32; 3], teleporter: [i32; 3]) -> Option<i32>;
    fn drain_source(&mut self, pos: [i32; 3], teleporter: [i32; 3], amount: i32);
    /// `TileEntityGeoGenerator.distributeLava`: the lava left over, or none when the block at the
    /// place is no geothermal generator.
    fn geo_takes_lava(&mut self, pos: [i32; 3], amount: i32) -> Option<i32>;
    /// `putInChestBucket` / `isBucketInChestAvaible`: a chest at the place holds an empty bucket.
    fn chest_has_bucket(&self, pos: [i32; 3]) -> bool;
    /// Turns the first empty bucket of a chest at the place into `filled` (an item id).
    fn chest_fill_bucket(&mut self, pos: [i32; 3], filled: &str) -> bool;
    /// `BlockSapling#c`: the sapling at a place grows (the glue makes its tree).
    fn grow_sapling(&mut self, pos: [i32; 3]);
    /// `BlockMushroom#c`: a huge mushroom grows at a place; whether it did.
    fn grow_mushroom(&mut self, pos: [i32; 3]) -> bool;
    /// `setBiomeAt`: the biome id of a column.
    fn set_biome(&mut self, x: i32, z: i32, biome: &str);
    /// `WorldInfo.setRaining(true)`.
    fn start_rain(&mut self);
}

/// The six blocks beside a place, in the order the Java tries them: up, down, +x, -x, +z, -z.
pub fn neighbours(pos: [i32; 3]) -> [[i32; 3]; 6] {
    let [x, y, z] = pos;
    [
        [x, y + 1, z],
        [x, y - 1, z],
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y, z + 1],
        [x, y, z - 1],
    ]
}
