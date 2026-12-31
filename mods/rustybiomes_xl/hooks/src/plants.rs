use crate::ground::{CRACKED_SAND, RED_ROCK};
use crate::quarter::full_id;
use mod_api::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Grass,
    Dirt,
    Sand,
    RidgeTop,
    WastelandTop,
    Other,
}

const PLANTS: [&str; 15] = [
    "autumn_shrub",
    "hydrangea",
    "buttercup",
    "purple_flower",
    "tiny_cactus",
    "root",
    "toadstool",
    "calla_lily",
    "brown_grass",
    "short_brown_grass",
    "dead_grass",
    "tall_dead_grass",
    "dead_yellow_grass",
    "cat_tail",
    "leaf_pile",
];

const GRASSES: [&str; 5] = [
    "brown_grass",
    "short_brown_grass",
    "dead_grass",
    "tall_dead_grass",
    "dead_yellow_grass",
];

const WOODS: [&str; 3] = ["redwood", "fir", "acacia"];

const LEAVES: [&str; 7] = [
    "brown_autumn_leaves",
    "orange_autumn_leaves",
    "purple_autumn_leaves",
    "yellow_autumn_leaves",
    "fir_leaves",
    "redwood_leaves",
    "acacia_leaves",
];

const LOGS: [&str; 5] = [
    "fir_log",
    "acacia_log",
    "redwood_quarter_log",
    "fir_quarter_log",
    "oak_quarter_log",
];

const LEAF_ODDS: (i32, i32) = (30, 60);
const WOOD_ODDS: (i32, i32) = (5, 5);
const SHAPE_ODDS: (i32, i32) = (20, 5);
const GRASS_ODDS: (i32, i32) = (60, 100);

pub fn ground_of(id: &str) -> Ground {
    match id {
        "minecraft:grass_block" => Ground::Grass,
        "minecraft:dirt" | "minecraft:coarse_dirt" => Ground::Dirt,
        "minecraft:sand" => Ground::Sand,
        RED_ROCK => Ground::RidgeTop,
        CRACKED_SAND => Ground::WastelandTop,
        _ => Ground::Other,
    }
}

pub fn stands(plant: &str, ground: Ground, water_beside: bool) -> bool {
    match plant {
        "cat_tail" => matches!(ground, Ground::Grass | Ground::Dirt) && water_beside,
        "tiny_cactus" => ground == Ground::Sand,
        "hydrangea" | "buttercup" | "purple_flower" | "calla_lily" => {
            matches!(ground, Ground::Grass | Ground::Dirt | Ground::RidgeTop)
        }
        "brown_grass" | "short_brown_grass" | "dead_grass" | "tall_dead_grass"
        | "dead_yellow_grass" => {
            matches!(
                ground,
                Ground::Grass | Ground::Dirt | Ground::RidgeTop | Ground::WastelandTop
            )
        }
        _ => matches!(ground, Ground::Grass | Ground::Dirt),
    }
}

fn id_at(level: &dyn LevelHost, pos: [i32; 3]) -> &str {
    level
        .block_state(pos)
        .and_then(|state| level.state_block(state))
        .unwrap_or("")
}

pub struct Plant(pub &'static str);

impl Plant {
    fn survives(&self, level: &dyn LevelHost, event: &CanSurviveEvent) -> bool {
        let BlockPos { x, y, z } = event.pos;
        let water_beside = [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]
            .into_iter()
            .any(|pos| id_at(level, pos) == "minecraft:water");
        let ground = ground_of(id_at(level, [x, y - 1, z]));
        stands(self.0, ground, water_beside)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        Some(self.survives(level, event))
    }
}

pub struct Fire(pub (i32, i32));

#[mod_api::horizon_part]
impl BlockPart for Fire {
    fn fire_odds(&self, _: &dyn LevelHost, _: &mut FireOddsEvent) -> Option<(i32, i32)> {
        Some(self.0)
    }
}

fn flammable() -> Vec<(String, (i32, i32))> {
    let mut table = Vec::new();
    table.extend(LEAVES.map(|name| (name.to_owned(), LEAF_ODDS)));
    table.extend(LOGS.map(|name| (name.to_owned(), WOOD_ODDS)));
    table.extend(GRASSES.map(|name| (name.to_owned(), GRASS_ODDS)));
    table.push(("leaf_pile".to_owned(), LEAF_ODDS));
    for wood in WOODS {
        table.push((format!("{wood}_planks"), SHAPE_ODDS));
        table.push((format!("{wood}_slab"), SHAPE_ODDS));
        table.push((format!("{wood}_stairs"), SHAPE_ODDS));
    }
    table
}

pub fn register(registrar: &mut dyn Registrar) {
    for name in PLANTS {
        let block = registrar.block_key(&full_id(name));
        registrar.block_part(block, Plant(name));
    }
    for (name, odds) in flammable() {
        let block = registrar.block_key(&full_id(&name));
        registrar.block_part(block, Fire(odds));
    }
}

pub fn tints(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    for (name, tint) in [
        ("redwood_leaves", VanillaTint::Foliage),
        ("leaf_pile", VanillaTint::Grass),
    ] {
        event
            .sources
            .register(vec![TintLayer::Vanilla(tint)], vec![full_id(name).into()]);
    }
}
