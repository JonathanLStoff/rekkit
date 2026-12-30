use super::{block_at, cells_between, AIR};
use crate::spell::projectile::{Hit, Tick};
use crate::world::{Act, Cell, Pos, World};
use rekkit_core::inventory::ItemStack;

const GROUND: [&str; 6] = [
    "minecraft:stone",
    "minecraft:cobblestone",
    "minecraft:sand",
    "minecraft:gravel",
    "minecraft:grass_block",
    "minecraft:dirt",
];

fn bounds(centre: Pos, horiz: i32, vert: i32) -> (Pos, Pos) {
    let [x, y, z] = centre;
    (
        [x - horiz, y - vert, z - horiz],
        [x + horiz, y + vert, z + horiz],
    )
}

fn smashed(id: &str) -> Option<&'static str> {
    match id {
        "minecraft:stone" => Some("minecraft:cobblestone"),
        "minecraft:cobblestone" => Some("minecraft:gravel"),
        "minecraft:gravel" => Some("minecraft:sand"),
        _ => None,
    }
}

fn breakable(cell: &Cell) -> bool {
    cell.id != AIR && cell.hardness != -1.0 && !cell.fluid
}

pub fn default(hit: &Hit<'_>, world: &mut World<'_>) {
    let Some((centre, _)) = hit.tile else { return };
    let reach = (0.5 * f64::from(hit.effect.levels.power) + 1.0) as i32;
    let (min, max) = bounds(centre, reach, reach);
    for (pos, cell) in cells_between(world, min, max) {
        if breakable(&cell) {
            world.act(Act::Break { pos, drops: true });
        }
    }
}

pub fn defensive(hit: &Hit<'_>, world: &mut World<'_>) {
    let Some((centre, _)) = hit.tile else { return };
    let power = i32::from(hit.effect.levels.power);
    let potency = i32::from(hit.effect.levels.potency);
    let (min, max) = bounds(centre, power, potency);
    for (pos, cell) in cells_between(world, min, max) {
        if cell.id != AIR && cell.hardness != -1.0 && world.view.random() < 0.6 {
            if let Some(next) = smashed(&cell.id) {
                world.set(pos, next);
            }
        }
    }
}

pub fn offensive(hit: &Hit<'_>, world: &mut World<'_>) {
    let Some(body) = hit.body else { return };
    let power = i32::from(hit.effect.levels.power);
    let depth = 3 * i32::from(hit.effect.levels.potency) + 1;
    let [x, y, z] = block_at(body.pos);
    let min = [x - power, y - depth, z - power];
    let max = [x + power, y - 1, z + power];
    for (pos, cell) in cells_between(world, min, max) {
        if breakable(&cell) && GROUND.contains(&cell.id.as_str()) {
            world.set(pos, AIR);
        }
    }
}

pub fn environmental(tick: &Tick<'_>, world: &mut World<'_>) -> u32 {
    let potency = i32::from(tick.effect.levels.potency);
    let max = (2.0 * 3.47_f64.powi(potency)) as u32;
    if tick.blocks_broken >= max {
        return 0;
    }
    let reach = i32::from(tick.effect.levels.power) + 1;
    let vert = (0.5 * f64::from(reach)) as i32;
    let (min, top) = bounds(block_at(tick.pos), reach, vert);
    let mut broken = tick.blocks_broken;
    for (pos, cell) in cells_between(world, min, top) {
        if broken >= max {
            break;
        }
        if !breakable(&cell) {
            continue;
        }
        if tick.silk {
            world.set(pos, AIR);
            let at = pos.map(|v| f64::from(v) + 0.5);
            world.act(Act::SpawnItem {
                stack: ItemStack::new(cell.id, 1),
                at,
            });
        } else {
            world.act(Act::Break { pos, drops: true });
        }
        broken += 1;
    }
    broken - tick.blocks_broken
}
