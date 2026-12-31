use crate::spell::effect::SpellEffect;
use crate::spell::tool::{cut, set_tier, Dig, Parts, ToolSpell};
use crate::world::World;

const MUNDANE: [&str; 6] = [
    "minecraft:stone",
    "minecraft:cobblestone",
    "minecraft:sand",
    "minecraft:gravel",
    "minecraft:dirt",
    "minecraft:netherrack",
];

pub fn keeps(id: &str, block: bool) -> bool {
    let raw_ore = id
        .split_once(':')
        .is_some_and(|(_, path)| path.starts_with("raw_"));
    (block || raw_ore) && !MUNDANE.contains(&id)
}

pub fn setup_default(effect: &SpellEffect, parts: &mut Parts) {
    set_tier(parts, 0, effect);
}

pub fn setup_defensive(effect: &SpellEffect, parts: &mut Parts) {
    set_tier(parts, 1, effect);
}

pub fn dig_area(tool: &ToolSpell, effect: &SpellEffect, dig: &Dig<'_>, world: &mut World<'_>) {
    let power = i32::from(effect.levels.power);
    let depth = 2 * i32::from(effect.levels.potency);
    let [x, y, z] = dig.at;
    let (mut nx, mut px, mut ny, mut py, mut nz, mut pz) =
        (power, power, power, power, power, power);
    match dig.side {
        0 => {
            ny = 0;
            py = depth;
        }
        1 => {
            py = 0;
            ny = depth;
        }
        2 => {
            nz = 0;
            pz = depth;
        }
        3 => {
            pz = 0;
            nz = depth;
        }
        4 => {
            nx = 0;
            px = depth;
        }
        5 => {
            px = 0;
            nx = depth;
        }
        _ => {}
    }
    let min = [x - nx, y - ny, z - nz];
    let max = [x + px, y + py, z + pz];
    for (pos, cell) in world.cells_in(min, max, min).cells {
        if pos != dig.at {
            cut(tool, dig, pos, &cell, world);
        }
    }
}
