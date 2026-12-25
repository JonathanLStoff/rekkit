//! Rubber trees: the sapling (`BlockRubSapling`), and those that come with the world
//! (`IC2#generate`, `WorldGenRubTree#a`).

use ic2::tree::{Ground, grow};
use mod_api::*;

const WOOD: &str = "industrialcraft_2:rubber_wood";
const LEAVES: &str = "industrialcraft_2:rubber_leaves";
const SAPLING: &str = "industrialcraft_2:rubber_tree_sapling";

fn update() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

#[derive(Clone, Copy)]
struct Blocks {
    wood: BlockKey,
    leaves: BlockKey,
}

pub fn register(r: &mut dyn Registrar) {
    let blocks = Blocks {
        wood: r.block_key(WOOD),
        leaves: r.block_key(LEAVES),
    };
    let sapling = r.block_key(SAPLING);
    r.block_part(sapling, Sapling(blocks));
    for (name, least, more) in [("taiga", 0, 3), ("forest", 1, 5), ("swamp", 5, 10)] {
        let trees = Trees {
            blocks,
            least,
            more,
        };
        r.register_feature_type(&format!("rubber_trees_{name}"), Vec::new(), trees);
    }
}

fn soil(id: &str) -> bool {
    let name = id.strip_prefix("minecraft:").unwrap_or(id);
    matches!(
        name,
        "grass_block"
            | "dirt"
            | "coarse_dirt"
            | "podzol"
            | "rooted_dirt"
            | "moss_block"
            | "farmland"
    )
}

fn air(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

/// The state a hole gives the wood.
fn hole(side: Option<&str>) -> String {
    side.map_or("none".to_string(), |side| format!("wet_{side}"))
}

/// A world that is there already.
struct Grown<'a> {
    level: &'a mut dyn LevelWriteHost,
    random: LegacyRandom,
    blocks: Blocks,
}

impl Grown<'_> {
    fn id(&self, pos: [i32; 3]) -> String {
        let state = self.level.block_state(pos);
        let block = state.and_then(|state| self.level.state_block(state));
        block.map_or(String::new(), str::to_string)
    }

    fn put(&mut self, pos: [i32; 3], block: BlockKey, property: (&str, &str)) {
        let states = self.level.block_states();
        if let Ok(state) = BlockState::of(
            &states,
            block,
            &[StateConstraint::new(property.0, property.1)],
        ) {
            self.level.set_block(pos, state, update());
        }
    }
}

impl Ground for Grown<'_> {
    fn air(&mut self, pos: [i32; 3]) -> bool {
        air(&self.id(pos))
    }

    fn roll(&mut self, n: u32) -> u32 {
        let roll = self.random.next_int_bound(n as i32);
        roll.map_or(0, |roll| roll as u32)
    }

    fn wood(&mut self, pos: [i32; 3], side: Option<&'static str>) {
        self.put(pos, self.blocks.wood, ("hole", &hole(side)));
    }

    fn leaves(&mut self, pos: [i32; 3], distance: u32) {
        let distance = distance.to_string();
        self.put(pos, self.blocks.leaves, ("distance", &distance));
    }
}

struct Sapling(Blocks);

impl Sapling {
    /// Grows a tree in one of `odds` cases.
    fn grow(&self, level: &mut dyn LevelWriteHost, pos: BlockPos, odds: i32) {
        let Some(mut random) = level.random() else {
            return;
        };
        let lucky = random.next_int_bound(odds).unwrap_or(1) == 0;
        let mut world = Grown {
            level,
            random,
            blocks: self.0,
        };
        let pos = [pos.x, pos.y, pos.z];
        if lucky && soil(&world.id([pos[0], pos[1] - 1, pos[2]])) {
            grow(&mut world, pos);
        }
        let random = world.random;
        world.level.set_random(random);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Sapling {
    /// In the place of the oak the template would grow.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let above = [event.pos.x, event.pos.y + 1, event.pos.z];
        if level.raw_brightness(above, 0) >= 9 {
            self.grow(level, event.pos, 30);
        }
        Flow::Cancel
    }

    fn is_valid_bonemeal_target(
        &self,
        _: LevelSide,
        _: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        Some(true)
    }

    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, event: &mut IsBonemealSuccessEvent) {
        event.success = true;
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        self.grow(level, event.pos, 1);
    }
}

/// The trees of a chunk: so many at least, and a random number more.
struct Trees {
    blocks: Blocks,
    least: i32,
    more: i32,
}

/// A chunk that is being made.
struct New<'a> {
    world: &'a mut dyn FeatureContext,
    blocks: Blocks,
}

impl New<'_> {
    fn id(&mut self, pos: [i32; 3]) -> String {
        // Reading outside the region would end the feature.
        if !self.world.ensure_can_write(pos) {
            return String::new();
        }
        let state = self.world.block(pos);
        let name = state.map(|state| self.world.metadata().name(state.block()));
        name.and_then(Result::ok)
            .map_or(String::new(), str::to_string)
    }

    fn put(&mut self, pos: [i32; 3], block: BlockKey, property: (&str, &str)) {
        if self.world.ensure_can_write(pos) {
            let state = self.world.state_with(block, &[property]);
            self.world.set_block(pos, state, update());
        }
    }
}

impl Ground for New<'_> {
    fn air(&mut self, pos: [i32; 3]) -> bool {
        air(&self.id(pos))
    }

    fn roll(&mut self, n: u32) -> u32 {
        self.world.random().next_int_bound(n as i32) as u32
    }

    fn wood(&mut self, pos: [i32; 3], side: Option<&'static str>) {
        self.put(pos, self.blocks.wood, ("hole", &hole(side)));
    }

    fn leaves(&mut self, pos: [i32; 3], distance: u32) {
        let distance = distance.to_string();
        self.put(pos, self.blocks.leaves, ("distance", &distance));
    }
}

impl FeatureType for Trees {
    fn place(
        &self,
        world: &mut dyn FeatureContext,
        [x, _, z]: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let mut new = New {
            world,
            blocks: self.blocks,
        };
        let count = self.least + new.roll(self.more as u32) as i32;
        if new.roll(100) as i32 + 1 > count * 2 {
            return Ok(false);
        }
        let mut at = [x + new.roll(16) as i32, z + new.roll(16) as i32];
        let mut left = count;
        let mut any = false;
        while left > 0 {
            let [x, z] = at;
            if new.world.ensure_can_write([x, 64, z])
                && let Some(y) = new.world.height(HeightmapType::WorldSurfaceWg, x, z)
            {
                let grows = soil(&new.id([x, y - 1, z])) && new.air([x, y, z]);
                let grown = grows && grow(&mut new, [x, y, z]);
                any |= grown;
                left -= if grown { 0 } else { 3 };
            }
            left -= 1;
            at = at.map(|c| c + new.roll(15) as i32 - 7);
        }
        Ok(any)
    }
}
