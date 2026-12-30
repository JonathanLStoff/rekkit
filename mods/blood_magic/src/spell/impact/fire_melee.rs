use super::{
    block_at, cells_between, cells_round, centre, compass, living, melee_hits, Strike, AIR,
};
use crate::world::{Act, Class, Pos, World};

const FIRE: &str = "minecraft:fire";
const FIRE_FUSE: &str = "blood_magic:fire_fuse";
const WATER: &str = "minecraft:water";
const FLOWING_WATER: &str = "minecraft:flowing_water";

pub fn default(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let hits = melee_hits(strike, world, 2.0 + 0.3 * f64::from(potency));
    let seconds = (3 * power + 3) as u32;
    for body in hits
        .iter()
        .filter(|body| body.class == Class::Mob)
        .take((potency + 1) as usize)
    {
        world.act(Act::Ignite {
            body: body.id,
            seconds,
        });
    }
}

pub fn offensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let hits = melee_hits(strike, world, 2.0 + 0.3 * f64::from(potency));
    for body in hits.iter().filter(|body| living(body)).take(1) {
        world.act(Act::Effect {
            body: body.id,
            id: FIRE_FUSE,
            ticks: 20 * (7 - power),
            amplifier: potency,
        });
    }
}

pub fn defensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let (dx, dz) = compass(strike.look);
    let width = potency + 1;
    let length = 5 * power + 3;
    let [x, y, z] = block_at(strike.at);
    let (x0, z0) = (x + dx, z + dz);
    let mut poses: Vec<Pos> = Vec::new();
    for i in -width..=width {
        for j in 0..length {
            for k in 0..3 {
                poses.push([x0 + i * dz + j * dx, y - 1 + k, z0 + i * dx + j * dz]);
            }
        }
    }
    let cells = cells_round(world, &poses);
    for pos in poses {
        if cells.get(&pos).is_some_and(|cell| cell.id == AIR) {
            world.set(pos, FIRE);
        }
    }
}

pub fn environmental(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = centre(strike, f64::from(3 * power + 2));
    let min = [x - potency, y - potency, z - potency];
    let max = [x + potency, y + potency, z + potency];
    for (pos, cell) in cells_between(world, min, max) {
        if cell.id == WATER || cell.id == FLOWING_WATER {
            world.set(pos, AIR);
        }
    }
}
