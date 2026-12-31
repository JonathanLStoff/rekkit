use super::{fan, fizz, Throw};
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Act, Pos, World};

pub const ENERGY: [u32; 4] = [100, 150, 350, 200];

const PARTICLE: &str = "mobSpell";
const AIR: &str = "minecraft:air";
const GLASS: &str = "minecraft:glass";
const STONE: &str = "minecraft:stone";
const SAND: &str = "minecraft:sand";
const DIRT: &str = "minecraft:dirt";
const WATER: &str = "minecraft:water";
const FLOWING_WATER: &str = "minecraft:flowing_water";

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::Mud {
        damage: 8,
        blind: false,
    })]
}

pub fn offensive_melee(_caster: &Caster, _world: &mut World<'_>) -> Vec<Throw> {
    fan(
        Shot::Mud {
            damage: 3,
            blind: true,
        },
        -1..=1,
        -1..=1,
        10.0,
        5.0,
        3,
    )
}

fn puff(world: &mut World<'_>, at: [f64; 3], count: u32) {
    for _ in 0..count {
        let mut pos = at;
        for v in &mut pos {
            *v += (world.view.random() - world.view.random()) * 3.0;
        }
        world.act(Act::Particles {
            name: PARTICLE,
            at: pos,
            motion: [0.0, 0.41, 1.0],
        });
    }
}

fn free(world: &World<'_>, taken: &[Pos], pos: Pos) -> bool {
    !taken.contains(&pos) && world.view.block(pos).is_some_and(|c| c.id == AIR)
}

fn place(world: &mut World<'_>, taken: &mut Vec<Pos>, pos: Pos, id: &str) {
    if free(world, taken, pos) {
        taken.push(pos);
        world.set(pos, id);
    }
}

pub fn defensive(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let (px, py, pz) = (x as i32, y.floor() as i32, z as i32);
    let mut taken: Vec<Pos> = Vec::new();
    place(world, &mut taken, [px, py + 3, pz], GLASS);
    for i in 0..4 {
        for j in 0..4 {
            place(world, &mut taken, [px + i - 1, py + j, pz - 2], STONE);
            place(world, &mut taken, [px + 2, py + j, pz - 1 + i], STONE);
            place(world, &mut taken, [px - i + 1, py + j, pz + 2], STONE);
            place(world, &mut taken, [px - 2, py + j, pz + 1 - i], STONE);
            place(world, &mut taken, [px - 1 + i, py + 3, pz - 1 + j], STONE);
        }
    }
    puff(world, caster.at, 20);
}

pub fn environmental(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let (px, py, pz) = (x as i32, y.floor() as i32, z as i32);
    for i in -3..=3 {
        for j in -1..=1 {
            for k in -3..=3 {
                let pos = [px + i, py + j, pz + k];
                let water = world
                    .view
                    .block(pos)
                    .is_some_and(|c| c.id == WATER || c.id == FLOWING_WATER);
                if water {
                    let id = if world.view.random() < 0.5 {
                        SAND
                    } else {
                        DIRT
                    };
                    world.set(pos, id);
                }
            }
        }
    }
    puff(world, caster.at, 16);
}
