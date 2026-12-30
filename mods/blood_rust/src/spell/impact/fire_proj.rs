use super::{block_at, cells_between, AIR};
use crate::spell::projectile::{Hit, Tick};
use crate::world::{Act, Pos, World};

const FIRE: &str = "minecraft:fire";

const LAVA: &str = "minecraft:lava[level=7]";

const WATER: &str = "minecraft:water";

fn around(centre: Pos, horiz: i32, vert: i32) -> (Pos, Pos) {
    let [x, y, z] = centre;
    (
        [x - horiz, y - vert, z - horiz],
        [x + horiz, y + vert, z + horiz],
    )
}

fn is_air(world: &mut World<'_>, pos: Pos) -> bool {
    cells_between(world, pos, pos)
        .get(&pos)
        .is_some_and(|cell| cell.id == AIR)
}

pub fn default(hit: &Hit<'_>, world: &mut World<'_>) {
    let pos = match (hit.tile, hit.body) {
        (Some((pos, _)), _) => pos,
        (None, Some(body)) => block_at(body.pos),
        (None, None) => return,
    };
    if is_air(world, pos) {
        world.set(pos, FIRE);
    }
}

pub fn defensive(hit: &Hit<'_>, world: &mut World<'_>) {
    if let Some(body) = hit.body {
        world.act(Act::Ignite {
            body: body.id,
            seconds: 3 * (u32::from(hit.effect.levels.potency) + 1),
        });
        return;
    }
    let Some((centre, _)) = hit.tile else { return };
    let reach = i32::from(hit.effect.levels.power);
    let (min, max) = around(centre, reach, reach);
    for (pos, cell) in cells_between(world, min, max) {
        if cell.id != AIR {
            world.act(Act::Smelt { pos });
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
        if cell.id == AIR {
            world.set(pos, LAVA);
        }
    }
}

pub fn environmental(tick: &Tick<'_>, world: &mut World<'_>) -> u32 {
    let reach = i32::from(tick.effect.levels.power) + 1;
    let vert = (0.5 * f64::from(reach)) as i32;
    let (min, max) = around(block_at(tick.pos), reach, vert);
    for (pos, cell) in cells_between(world, min, max) {
        if cell.fluid && cell.id.as_str() == WATER {
            world.set(pos, AIR);
        }
    }
    0
}
