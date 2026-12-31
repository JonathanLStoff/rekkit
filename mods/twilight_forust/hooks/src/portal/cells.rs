use mod_api::*;
use twilight_forust::portal::{Cell, PORTAL};

pub const POOL: [[i32; 2]; 4] = [[0, 0], [1, 0], [0, 1], [1, 1]];
pub const RING: [[i32; 2]; 12] = [
    [-1, -1],
    [0, -1],
    [1, -1],
    [2, -1],
    [-1, 2],
    [0, 2],
    [1, 2],
    [2, 2],
    [-1, 0],
    [-1, 1],
    [2, 0],
    [2, 1],
];

pub fn classify(name: Option<&str>) -> Cell {
    match name {
        None => Cell::Other,
        Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air") => Cell::Other,
        Some("minecraft:water" | PORTAL) => Cell::Water,
        Some(
            "minecraft:grass_block"
            | "minecraft:dirt"
            | "minecraft:podzol"
            | "minecraft:coarse_dirt"
            | "minecraft:rooted_dirt"
            | "minecraft:moss_block",
        ) => Cell::Ground,
        Some(name) if is_nature(name) => Cell::Nature,
        Some(_) => Cell::Solid,
    }
}

fn is_nature(name: &str) -> bool {
    [
        "flower",
        "tulip",
        "poppy",
        "orchid",
        "allium",
        "dandelion",
        "fern",
        "grass",
        "sapling",
        "lily",
    ]
    .iter()
    .any(|word| name.contains(word))
}

pub fn block_at(at: [f64; 3]) -> [i32; 3] {
    [
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    ]
}

pub fn name_at(host: &dyn ServerHost, level: LevelRef, at: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, at)?;
    Some(state.block().id(host).to_string())
}

pub fn cell_at(host: &dyn ServerHost, level: LevelRef, at: [i32; 3]) -> Cell {
    classify(name_at(host, level, at).as_deref())
}

pub fn read_frame(
    read: &dyn Fn([i32; 3]) -> Cell,
    ox: i32,
    oz: i32,
    y: i32,
) -> ([Cell; 4], [Cell; 4], [Cell; 12], [Cell; 12]) {
    let pool = std::array::from_fn(|i| read([ox + POOL[i][0], y, oz + POOL[i][1]]));
    let under = std::array::from_fn(|i| read([ox + POOL[i][0], y - 1, oz + POOL[i][1]]));
    let ring = std::array::from_fn(|i| read([ox + RING[i][0], y, oz + RING[i][1]]));
    let above = std::array::from_fn(|i| read([ox + RING[i][0], y + 1, oz + RING[i][1]]));
    (pool, under, ring, above)
}

pub fn server_reader<'a>(
    host: &'a dyn ServerHost,
    level: LevelRef,
) -> impl Fn([i32; 3]) -> Cell + 'a {
    move |at| cell_at(host, level, at)
}
