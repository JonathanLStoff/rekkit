use super::{fan, fizz, Throw};
use crate::spell::block_of;
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Pos, World};

pub const ENERGY: [u32; 4] = [100, 200, 150, 100];

const AIR: &str = "minecraft:air";
const WATER: &str = "minecraft:water";
const FLOWING_WATER: &str = "minecraft:flowing_water";
const ICE: &str = "minecraft:ice";

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::Ice { damage: 6 })]
}

pub fn offensive_melee(_caster: &Caster, _world: &mut World<'_>) -> Vec<Throw> {
    fan(Shot::Ice { damage: 6 }, -2..=2, 0..=0, 5.0, 0.0, 2)
}

fn freeze_air(world: &mut World<'_>, min: Pos, max: Pos) {
    for (pos, cell) in world.cells_in(min, max, min).cells {
        if cell.id == AIR {
            world.set(pos, ICE);
        }
    }
}

pub fn defensive(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = block_of(caster.at);

    let pitch = (-caster.look[1]).asin().to_degrees();
    let yaw = (-caster.look[0])
        .atan2(caster.look[2])
        .to_degrees()
        .rem_euclid(360.0);
    let (min, max) = if pitch > 40.0 {
        ([x - 2, y - 1, z - 2], [x + 2, y - 1, z + 2])
    } else if pitch < -40.0 {
        ([x - 2, y + 3, z - 2], [x + 2, y + 3, z + 2])
    } else if (315.0..360.0).contains(&yaw) || (0.0..45.0).contains(&yaw) {
        ([x - 2, y, z + 2], [x + 2, y + 4, z + 2])
    } else if (45.0..135.0).contains(&yaw) {
        ([x - 2, y, z - 2], [x - 2, y + 4, z + 2])
    } else if (135.0..225.0).contains(&yaw) {
        ([x - 2, y, z - 2], [x + 2, y + 4, z - 2])
    } else {
        ([x + 2, y, z - 2], [x + 2, y + 4, z + 2])
    };
    freeze_air(world, min, max);
}

pub fn environmental(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = block_of(caster.at);
    let min = [x - 4, y - 3, z - 3];
    let max = [x + 2, y + 3, z + 3];
    for (pos, cell) in world.cells_in(min, max, min).cells {
        if cell.id == WATER || cell.id == FLOWING_WATER {
            world.set(pos, ICE);
        }
    }
}
