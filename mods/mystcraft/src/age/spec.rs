use serde::{Deserialize, Serialize};

pub const AIR: &str = "minecraft:air";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockKind {
    Block,
    Terrain,
    Solid,
    Structure,
    Sea,
    Fluid,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockRef {
    pub id: String,
    pub meta: u8,
    pub factor: i32,
    pub uses: Vec<BlockKind>,
}

impl BlockRef {
    pub fn new(id: &str, meta: u8, uses: &[BlockKind]) -> Self {
        Self {
            id: id.to_string(),
            meta,
            factor: 0,
            uses: uses.to_vec(),
        }
    }

    pub fn allows(&self, kind: BlockKind) -> bool {
        kind == BlockKind::Block || self.uses.contains(&kind)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    pub colour: [f32; 3],
    pub ticks: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Gradient {
    pub stops: Vec<Stop>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Celestial {
    pub wavelength: f32,
    pub angle: f32,
    pub phase: f32,
    pub gradient: Option<Gradient>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum Body {
    #[default]
    Vanilla,
    Hidden,
    Drawn(Celestial),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sky {
    pub sun: Vec<Body>,
    pub moon: Vec<Body>,
    pub stars: Vec<Body>,
    pub rainbow: Vec<f32>,
    pub sky_colour: Vec<Gradient>,
    pub night_colour: Vec<Gradient>,
    pub fog: Vec<Gradient>,
    pub cloud: Vec<Gradient>,
    pub end_background: Option<Gradient>,
    pub sunset: Option<Gradient>,
    pub hide_horizon: bool,
    pub hide_void: bool,
    pub horizon: f32,
    pub cloud_height: f32,
}

impl Default for Sky {
    fn default() -> Self {
        Self {
            sun: Vec::new(),
            moon: Vec::new(),
            stars: Vec::new(),
            rainbow: Vec::new(),
            sky_colour: Vec::new(),
            night_colour: Vec::new(),
            fog: Vec::new(),
            cloud: Vec::new(),
            end_background: None,
            sunset: None,
            hide_horizon: false,
            hide_void: false,
            horizon: 64.0,
            cloud_height: 128.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Rain {
    #[default]
    Natural,
    Off,
    On,
    Cycle {
        on: i32,
        cooldown: i32,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    pub rain: Rain,
    pub thunder: Rain,
    pub fixed_biome: Option<String>,
    pub snow: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lighting {
    #[default]
    Normal,
    Dark,
    Bright,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terrain {
    #[default]
    Vanilla,
    Normal,
    Flat,
    Nether,
    End,
    Void,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layout {
    #[default]
    Vanilla,
    Single,
    Checkers,
    Zoom(u8),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Feature {
    Lakes,
    LavaLakes,
    Obelisks,
    Mineshafts,
    Strongholds,
    NetherFortress,
    Skylands,
    Tendrils { filler: Option<BlockRef> },
    Caves,
    Ravines,
    DenseOres,
    StarFissure,
    Crystals { glowstone: bool },
    HugeTrees,
    Villages,
    Dungeons,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Potion {
    Weakness,
    Poison,
    Slowness,
    MiningFatigue,
    Hunger,
    JumpBoost,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    Accelerated,
    Explosions,
    Lightning { gradient: Option<Gradient> },
    Meteors,
    Scorch { level: i32 },
    Potion { potion: Potion, level: i32 },
    Provider { id: String, level: i32 },
}

fn stored_ground_level() -> Option<f32> {
    Some(64.0)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgeSpec {
    pub name: String,
    pub seed: i64,
    pub symbols: Vec<String>,
    pub instability: i32,
    pub terrain: Terrain,
    #[serde(default = "stored_ground_level")]
    pub ground_level: Option<f32>,
    pub sea: i32,
    pub sea_block: Option<BlockRef>,
    pub fill_block: Option<BlockRef>,
    pub layout: Layout,
    pub biomes: Vec<String>,
    pub features: Vec<Feature>,
    pub sky: Sky,
    pub weather: Weather,
    pub lighting: Lighting,
    pub effects: Vec<Effect>,
}

impl Default for AgeSpec {
    fn default() -> Self {
        Self {
            name: String::new(),
            seed: 0,
            symbols: Vec::new(),
            instability: 0,
            terrain: Terrain::Vanilla,
            ground_level: None,
            sea: 63,
            sea_block: None,
            fill_block: None,
            layout: Layout::Vanilla,
            biomes: Vec::new(),
            features: Vec::new(),
            sky: Sky::default(),
            weather: Weather::default(),
            lighting: Lighting::default(),
            effects: Vec::new(),
        }
    }
}
