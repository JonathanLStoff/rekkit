use mod_api::*;
use std::borrow::Cow;
use std::sync::Mutex;
use twilight_forust::portal::{BUILD_HEIGHT, ID};
use twilight_forust::world::{Atlas, Block, fill};

pub struct Keys {
    water: BlockKey,
    ice: BlockKey,
    stone: BlockKey,
    dirt: BlockKey,
    grass: BlockKey,
    podzol: BlockKey,
    mycelium: BlockKey,
    sand: BlockKey,
    sandstone: BlockKey,
    gravel: BlockKey,
    snow: BlockKey,
    bedrock: BlockKey,
}

impl Keys {
    fn get(&self, block: Block) -> Option<BlockKey> {
        match block {
            Block::Air => None,
            Block::Water => Some(self.water),
            Block::Ice => Some(self.ice),
            Block::Stone => Some(self.stone),
            Block::Dirt => Some(self.dirt),
            Block::Grass => Some(self.grass),
            Block::Podzol => Some(self.podzol),
            Block::Mycelium => Some(self.mycelium),
            Block::Sand => Some(self.sand),
            Block::Sandstone => Some(self.sandstone),
            Block::Gravel => Some(self.gravel),
            Block::Snow => Some(self.snow),
            Block::Bedrock => Some(self.bedrock),
        }
    }
}

pub struct Terrain {
    keys: Keys,
    atlas: Mutex<Option<Atlas>>,
}

impl Terrain {
    fn atlas(&self, seed: i64) -> Atlas {
        let mut slot = self.atlas.lock().unwrap_or_else(|e| e.into_inner());
        match *slot {
            Some(atlas) if atlas.seed() == seed => atlas,
            _ => {
                let atlas = Atlas::new(seed);
                *slot = Some(atlas);
                atlas
            }
        }
    }
}

impl ChunkGenerator for Terrain {
    fn create_biomes(&self, chunk: &mut dyn ChunkBiomes) {
        let atlas = self.atlas(chunk.seed());
        chunk.fill_biomes_from_noise(&mut |q| {
            let biome = atlas.biome_at(q[0] * 4, q[2] * 4);
            Cow::Owned(format!("{ID}:{}", biome_name(biome)))
        });
    }

    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let atlas = self.atlas(chunk.seed());
        let pos = chunk.pos();
        let shape = fill(&atlas, pos.x, pos.z);
        for x in 0..16 {
            for z in 0..16 {
                for y in 0..BUILD_HEIGHT as usize {
                    if let Some(key) = self.keys.get(shape.block(x, y, z)) {
                        let state = chunk.state(key);
                        chunk.set_block(
                            [pos.x * 16 + x as i32, y as i32, pos.z * 16 + z as i32],
                            state,
                        );
                    }
                }
            }
        }
    }
}

pub fn terrain(r: &mut dyn Registrar) -> Terrain {
    Terrain {
        keys: Keys {
            water: r.block_key("minecraft:water"),
            ice: r.block_key("minecraft:ice"),
            stone: r.block_key("minecraft:stone"),
            dirt: r.block_key("minecraft:dirt"),
            grass: r.block_key("minecraft:grass_block"),
            podzol: r.block_key("minecraft:podzol"),
            mycelium: r.block_key("minecraft:mycelium"),
            sand: r.block_key("minecraft:sand"),
            sandstone: r.block_key("minecraft:sandstone"),
            gravel: r.block_key("minecraft:gravel"),
            snow: r.block_key("minecraft:snow_block"),
            bedrock: r.block_key("minecraft:bedrock"),
        },
        atlas: Mutex::new(None),
    }
}

pub use twilight_forust::world::terrain::biome_name;
