//! Cover items and blocks by name, and the parts one shared block holds (`CoverLib`'s materials,
//! as `RedPowerBase` and `RedPowerWorld` number them).

use super::multipart::{cover_value_to_damage, damage_to_cover_data, ray_box, TileCovered};

/// The materials with their original numbers, which saved covers keep.
const MATERIALS: [(u8, &str); 64] = [
    (0, "cobblestone"),
    (1, "stone"),
    (2, "oak_planks"),
    (3, "sandstone"),
    (4, "mossy_cobblestone"),
    (5, "bricks"),
    (6, "obsidian"),
    (7, "glass"),
    (8, "dirt"),
    (9, "clay"),
    (10, "bookshelf"),
    (11, "netherrack"),
    (12, "oak_log"),
    (13, "spruce_log"),
    (14, "birch_log"),
    (15, "soul_sand"),
    (16, "smooth_stone"),
    (17, "iron_block"),
    (18, "gold_block"),
    (19, "diamond_block"),
    (20, "lapis_block"),
    (21, "snow_block"),
    (22, "pumpkin"),
    (23, "stone_bricks"),
    (24, "mossy_stone_bricks"),
    (25, "cracked_stone_bricks"),
    (26, "nether_bricks"),
    (27, "chiseled_stone_bricks"),
    (28, "spruce_planks"),
    (29, "birch_planks"),
    (30, "jungle_planks"),
    (31, "chiseled_sandstone"),
    (32, "white_wool"),
    (33, "orange_wool"),
    (34, "magenta_wool"),
    (35, "light_blue_wool"),
    (36, "yellow_wool"),
    (37, "lime_wool"),
    (38, "pink_wool"),
    (39, "gray_wool"),
    (40, "light_gray_wool"),
    (41, "cyan_wool"),
    (42, "purple_wool"),
    (43, "blue_wool"),
    (44, "brown_wool"),
    (45, "green_wool"),
    (46, "red_wool"),
    (47, "black_wool"),
    (48, "marble"),
    (49, "basalt"),
    (50, "marble_brick"),
    (51, "basalt_cobblestone"),
    (52, "basalt_brick"),
    (53, "rubber_log"),
    (54, "block_ruby"),
    (55, "block_green_sapphire"),
    (56, "block_sapphire"),
    (57, "basalt_chiseled"),
    (58, "basalt_paver"),
    (64, "cut_sandstone"),
    (65, "jungle_log"),
    (66, "block_silver"),
    (67, "block_tin"),
    (68, "copper_block"),
];

/// The thicknesses the port has as items, with the plate's item damage class.
const SIZES: [(i32, &str); 3] = [(0, "cover"), (16, "panel"), (17, "half")];

/// The `facing` of a lone cover block in each face slot: it looks away from the face it lies on.
const FACINGS: [&str; 6] = ["up", "down", "south", "north", "east", "west"];

/// Every cover, panel and half block.
pub fn ids() -> impl Iterator<Item = String> {
    SIZES.iter().flat_map(|(_, size)| {
        MATERIALS
            .iter()
            .map(move |(_, material)| format!("rustpower_2:{size}_{material}"))
    })
}

/// A cover item's plate damage.
pub fn damage(id: &str) -> Option<i32> {
    let (size, material) = id.strip_prefix("rustpower_2:")?.split_once('_')?;
    let class = SIZES.iter().find(|s| s.1 == size)?.0;
    let number = MATERIALS.iter().find(|m| m.1 == material)?.0;
    Some(class << 8 | i32::from(number))
}

/// The item of the cover `cov` in `slot`.
pub fn id(slot: usize, cov: i32) -> Option<String> {
    let damage = cover_value_to_damage(slot, cov);
    let size = SIZES.iter().find(|s| s.0 == damage >> 8)?.1;
    let material = MATERIALS
        .iter()
        .find(|m| i32::from(m.0) == damage & 0xFF)?
        .1;
    Some(format!("rustpower_2:{size}_{material}"))
}

/// The slots and values of the covers in `tile`.
pub fn parts(tile: &TileCovered) -> impl Iterator<Item = (usize, i32)> + '_ {
    let held = tile.covers.iter().enumerate();
    held.filter(|(slot, _)| tile.cover_sides & (1 << slot) != 0)
        .map(|(slot, &cov)| (slot, i32::from(cov)))
}

/// A lone cover block as a tile.
pub fn lone(block: &str, facing: &str) -> Option<TileCovered> {
    let slot = FACINGS.iter().position(|&f| f == facing)?;
    let mut tile = TileCovered {
        cover_sides: 1 << slot,
        ..TileCovered::default()
    };
    tile.covers[slot] = (damage_to_cover_data(damage(block)?) & 0xFFFF) as i16;
    Some(tile)
}

/// The lone cover block, and its facing, that stands for a tile with one face cover.
pub fn as_lone(tile: &TileCovered) -> Option<(String, &'static str)> {
    let mut held = parts(tile);
    let (slot, cov) = held.next()?;
    if held.next().is_some() {
        return None;
    }
    Some((id(slot, cov)?, FACINGS.get(slot)?))
}

/// The part whose surface `point` (from the block's corner) is on, seen against `normal`.
pub fn part_at(tile: &TileCovered, point: [f64; 3], normal: [i32; 3]) -> Option<usize> {
    let inside: [f64; 3] = std::array::from_fn(|i| point[i] - f64::from(normal[i]) * 0.01);
    parts(tile).map(|(slot, _)| slot).find(|&slot| {
        tile.part_bounds(slot).is_some_and(|b| {
            (0..3).all(|i| (f64::from(b[i])..=f64::from(b[i + 3])).contains(&inside[i]))
        })
    })
}

/// The first part a look from `eye` along `view` meets, both from the block's corner.
pub fn looked_at(tile: &TileCovered, eye: [f64; 3], view: [f64; 3]) -> Option<usize> {
    let end: [f64; 3] = std::array::from_fn(|i| eye[i] + view[i] * 16.0);
    let distance = |slot: usize| {
        let bounds = tile.part_bounds(slot)?.map(f64::from);
        Some(ray_box(&bounds, eye, end)?.dist_sq)
    };
    parts(tile)
        .filter_map(|(slot, _)| Some((distance(slot)?, slot)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, slot)| slot)
}
