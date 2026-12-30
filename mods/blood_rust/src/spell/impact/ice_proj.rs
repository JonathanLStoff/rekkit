use super::{block_at, cells_between, living, AIR};
use crate::spell::projectile::{Hit, Tick};
use crate::world::{Act, Cell, Pos, World};

const ICE: &str = "minecraft:ice";

const SNOW: &str = "minecraft:snow_block";

const SLOWNESS: &str = "minecraft:slowness";

const WATER: &str = "minecraft:water";

const SIDES: [Pos; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

fn around(centre: Pos, horiz: i32, vert: i32) -> (Pos, Pos) {
    let [x, y, z] = centre;
    (
        [x - horiz, y - vert, z - horiz],
        [x + horiz, y + vert, z + horiz],
    )
}

fn freezes(cell: &Cell) -> bool {
    cell.fluid && cell.source && cell.id.as_str() == WATER
}

fn freeze(world: &mut World<'_>, min: Pos, max: Pos) {
    for (pos, cell) in cells_between(world, min, max) {
        if freezes(&cell) {
            world.set(pos, ICE);
        }
    }
}

pub fn default(hit: &Hit<'_>, world: &mut World<'_>) {
    let Some((pos, side)) = hit.tile else { return };
    let [dx, dy, dz] = SIDES[usize::from(side)];
    let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    if cells_between(world, next, next)
        .get(&next)
        .is_some_and(|cell| cell.id == AIR)
    {
        world.set(next, ICE);
    }
}

pub fn defensive(hit: &Hit<'_>, world: &mut World<'_>) {
    let Some((centre, _)) = hit.tile else { return };
    let horiz = i32::from(hit.effect.levels.power) + 1;
    let vert = i32::from(hit.effect.levels.potency);
    let (min, max) = around(centre, horiz, vert);
    let cells = cells_between(world, [min[0], min[1] - 1, min[2]], max);
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                match cells.get(&pos) {
                    Some(cell) if freezes(cell) => {
                        world.set(pos, ICE);
                    }
                    Some(cell)
                        if cell.id == AIR
                            && cells
                                .get(&[x, y - 1, z])
                                .is_some_and(|below| below.id != AIR) =>
                    {
                        world.set(pos, SNOW);
                    }
                    _ => {}
                }
            }
        }
    }
}

pub fn offensive(hit: &Hit<'_>, world: &mut World<'_>) {
    let Some(body) = hit.body else { return };
    if !living(body) {
        return;
    }
    world.act(Act::Effect {
        body: body.id,
        id: SLOWNESS,
        ticks: 60 * (i32::from(hit.effect.levels.power) + 1),
        amplifier: i32::from(hit.effect.levels.potency),
    });
}

pub fn environmental(tick: &Tick<'_>, world: &mut World<'_>) -> u32 {
    let horiz = i32::from(tick.effect.levels.power) + 1;
    let vert = i32::from(tick.effect.levels.potency) + 1;
    let (min, max) = around(block_at(tick.pos), horiz, vert);
    freeze(world, min, max);
    0
}
