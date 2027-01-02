use ex::worldgen::{self, Block};
use mod_api::*;

pub struct SlimeIsland {
    pub soil: BlockKey,
    pub grass: BlockKey,
    pub fluid: BlockKey,
    pub air: BlockKey,
    pub tuft: BlockKey,
    pub trunk: BlockKey,
    pub leaf: BlockKey,
}

impl SlimeIsland {
    fn state(&self, context: &dyn FeatureContext, block: Block) -> BlockState {
        let key = match block {
            Block::Soil => self.soil,
            Block::Grass => self.grass,
            Block::Fluid => self.fluid,
            Block::Air => self.air,
            Block::Tuft => self.tuft,
            Block::Trunk => self.trunk,
            Block::Leaf => self.leaf,
        };
        context.state(key)
    }
}

impl FeatureType for SlimeIsland {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        [ox, _oy, oz]: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let seed = context.seed().unwrap_or(0);
        let sea = context.sea_level().unwrap_or(63);
        let (chunk_x, chunk_z) = (
            ox.div_euclid(worldgen::CHUNK),
            oz.div_euclid(worldgen::CHUNK),
        );
        let mut placed = false;
        for dx in -worldgen::ISLAND_REACH..=worldgen::ISLAND_REACH {
            for dz in -worldgen::ISLAND_REACH..=worldgen::ISLAND_REACH {
                let Some(island) = worldgen::island_of_chunk(seed, chunk_x + dx, chunk_z + dz, sea)
                else {
                    continue;
                };
                for (pos, block) in worldgen::island_writes(&island) {
                    let own = pos[0].div_euclid(worldgen::CHUNK) == chunk_x
                        && pos[2].div_euclid(worldgen::CHUNK) == chunk_z;
                    if !own || !context.ensure_can_write(pos) {
                        continue;
                    }
                    let state = self.state(context, block);
                    context.set_block(pos, state, BlockUpdateFlags::CLIENTS);
                    placed = true;
                }
            }
        }
        Ok(placed)
    }
}
