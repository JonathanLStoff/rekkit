pub mod layers;
pub mod noise;
pub mod random;
pub mod small;
pub mod terrain;

pub use terrain::{fill, Block, ChunkShape};

use layers::{final_map, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biome {
    Lake,
    TwilightForest,
    DenseForest,
    Highlands,
    Mushrooms,
    Swamp,
    Stream,
    Snow,
    Glacier,
    Clearing,
    ClearingBorder,
    LakeBorder,
    DeepMushrooms,
    MajorFeature,
    MinorFeature,
    DarkForest,
    EnchantedForest,
    FireSwamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Top {
    Grass,
    Podzol,
    Mycelium,
    Sand,
    Snow,
    Gravel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filler {
    Dirt,
    Sand,
    Stone,
    Gravel,
}

impl Top {
    pub fn block(self) -> Block {
        match self {
            Top::Grass => Block::Grass,
            Top::Podzol => Block::Podzol,
            Top::Mycelium => Block::Mycelium,
            Top::Sand => Block::Sand,
            Top::Snow => Block::Snow,
            Top::Gravel => Block::Gravel,
        }
    }
}

impl Filler {
    pub fn block(self) -> Block {
        match self {
            Filler::Dirt => Block::Dirt,
            Filler::Sand => Block::Sand,
            Filler::Stone => Block::Stone,
            Filler::Gravel => Block::Gravel,
        }
    }
}

impl Biome {
    pub const ALL: [Biome; 18] = [
        Biome::Lake,
        Biome::TwilightForest,
        Biome::DenseForest,
        Biome::Highlands,
        Biome::Mushrooms,
        Biome::Swamp,
        Biome::Stream,
        Biome::Snow,
        Biome::Glacier,
        Biome::Clearing,
        Biome::ClearingBorder,
        Biome::LakeBorder,
        Biome::DeepMushrooms,
        Biome::MajorFeature,
        Biome::MinorFeature,
        Biome::DarkForest,
        Biome::EnchantedForest,
        Biome::FireSwamp,
    ];

    pub const fn id(self) -> i32 {
        self as i32 + 1
    }

    pub fn from_id(id: i32) -> Option<Biome> {
        Self::ALL.iter().copied().find(|biome| biome.id() == id)
    }

    pub const fn base_height(self) -> f64 {
        match self {
            Biome::Lake => -1.9,
            Biome::Stream => -0.75,
            Biome::Swamp | Biome::FireSwamp => -0.25,
            Biome::Clearing => 0.01,
            Biome::DarkForest => 0.05,
            Biome::DenseForest | Biome::DeepMushrooms => 0.15,
            Biome::Highlands => 2.5,
            _ => 0.1,
        }
    }

    pub const fn variation(self) -> f64 {
        match self {
            Biome::Lake => 0.5,
            Biome::Stream => -0.1,
            Biome::Swamp | Biome::FireSwamp | Biome::Clearing => 0.0,
            Biome::DarkForest => 0.05,
            Biome::DenseForest | Biome::DeepMushrooms | Biome::Highlands => 0.4,
            Biome::Snow | Biome::Glacier => 0.2,
            _ => 0.3,
        }
    }

    pub const fn temperature(self) -> f64 {
        match self {
            Biome::Lake => 0.66,
            Biome::Stream | Biome::Highlands => 0.5,
            Biome::Swamp | Biome::Clearing | Biome::DeepMushrooms => 0.8,
            Biome::Snow => 0.125,
            Biome::Glacier => 0.0,
            Biome::FireSwamp => 1.0,
            _ => 0.7,
        }
    }

    pub const fn top(self) -> Top {
        match self {
            Biome::Lake | Biome::Stream | Biome::LakeBorder => Top::Sand,
            Biome::Mushrooms => Top::Podzol,
            Biome::DeepMushrooms => Top::Mycelium,
            Biome::Snow => Top::Snow,
            Biome::Glacier => Top::Gravel,
            _ => Top::Grass,
        }
    }

    pub const fn filler(self) -> Filler {
        match self {
            Biome::Lake | Biome::Stream => Filler::Sand,
            Biome::Highlands => Filler::Stone,
            Biome::Glacier => Filler::Gravel,
            _ => Filler::Dirt,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Atlas {
    seed: i64,
}

impl Atlas {
    pub fn new(seed: i64) -> Self {
        Self { seed }
    }

    pub fn seed(&self) -> i64 {
        self.seed
    }

    pub fn biome_at(&self, x: i32, z: i32) -> Biome {
        self.biomes(x.div_euclid(4), z.div_euclid(4), 1, 1)
            .first()
            .copied()
            .unwrap_or(Biome::TwilightForest)
    }

    pub fn biomes(&self, x: i32, z: i32, width: usize, depth: usize) -> Vec<Biome> {
        final_map(
            self.seed,
            Rect {
                x,
                z,
                w: width,
                h: depth,
            },
        )
        .into_iter()
        .map(|id| Biome::from_id(id).unwrap_or(Biome::TwilightForest))
        .collect()
    }
}
