use super::{fan, fizz, Throw};
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Act, Body, Class, World};

pub const ENERGY: [u32; 4] = [250, 350, 500, 750];

const PARTICLE: &str = "mobSpell";
const AIR: &str = "minecraft:air";
const WATER: &str = "minecraft:water";

fn living(body: &Body) -> bool {
    matches!(body.class, Class::Player | Class::Mob)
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

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::Water { damage: 8 })]
}

pub fn offensive_melee(_caster: &Caster, _world: &mut World<'_>) -> Vec<Throw> {
    fan(Shot::Water { damage: 3 }, -1..=1, -1..=1, 10.0, 5.0, 3)
}

pub fn defensive(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let bodies = world
        .view
        .bodies([x - 3.0, y - 3.0, z - 3.0], [x + 4.0, y + 5.0, z + 4.0]);
    for body in bodies.iter().filter(|b| b.id != caster.body && living(b)) {
        let level: f32 = if body.fire_immune { 2.0 } else { 1.0 };
        world.act(Act::Hurt {
            body: body.id,
            amount: 2.0 * level,
            cause: "drown",
            by: None,
        });
        world.act(Act::Effect {
            body: body.id,
            id: "drowning",
            ticks: 100,
            amplifier: level as i32 - 1,
        });
    }
    puff(world, caster.at, 20);
}

pub fn environmental(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let (px, py, pz) = (x as i32, y.floor() as i32, z as i32);
    for i in -2..=2 {
        for j in -2..=2 {
            let pos = [px + i, py, pz + j];
            if world.view.block(pos).is_some_and(|c| c.id == AIR) {
                world.set(pos, WATER);
            }
        }
    }
    puff(world, caster.at, 16);
}
