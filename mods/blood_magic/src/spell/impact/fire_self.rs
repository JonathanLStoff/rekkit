use super::{block_at, cells_between, Strike, AIR};
use crate::world::{Act, World};

const LAVA: &str = "minecraft:lava[level=7]";
const FIRE: &str = "minecraft:fire";
const FLAME_CLOAK: &str = "blood_magic:flame_cloak";

pub fn default(strike: &Strike<'_>, world: &mut World<'_>) {
    let Some(body) = strike.body else { return };
    let power = f64::from(strike.effect.levels.power);
    let potency = f64::from(strike.effect.levels.potency);
    let seconds = (10.0 * 1.5_f64.powf(power + 1.5 * potency)) as u32;
    world.act(Act::Ignite { body, seconds });
}

pub fn offensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let Some(body) = strike.body else { return };
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    world.act(Act::Effect {
        body,
        id: FLAME_CLOAK,
        ticks: 300 * (2 * power + 1),
        amplifier: potency,
    });
}

pub fn defensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = block_at(strike.at);
    let min = [x - power, y - (3 * potency + 1), z - power];
    let max = [x + power, y - 1, z + power];
    for (pos, cell) in cells_between(world, min, max) {
        if cell.id == AIR {
            world.set(pos, LAVA);
        }
    }
}

pub fn environmental(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = block_at(strike.at);
    let min = [x - power, y - power, z - power];
    let max = [x + power, y + power, z + power];
    for (pos, cell) in cells_between(world, min, max) {
        if cell.id == AIR {
            world.set(pos, FIRE);
        }
    }
    let ring = potency - 1;
    let min = [x - ring, y - ring, z - ring];
    let max = [x + ring, y + ring, z + ring];
    for (pos, cell) in cells_between(world, min, max) {
        if cell.id != AIR {
            world.act(Act::Smelt { pos });
        }
    }
}
