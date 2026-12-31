use super::{fizz, Throw};
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Act, Body, Class, World};

pub const ENERGY: [u32; 4] = [100, 300, 500, 400];

const EYE: f64 = 1.62;
const WAIST: f64 = 0.9;
const PARTICLE: &str = "mobSpell";

fn living(body: &Body) -> bool {
    matches!(body.class, Class::Player | Class::Mob)
}

fn sparks(world: &mut World<'_>, at: [f64; 3], count: u32) {
    for _ in 0..count {
        let mut pos = at;
        for v in &mut pos {
            *v += world.view.random() - world.view.random();
        }
        world.act(Act::Particles {
            name: PARTICLE,
            at: pos,
            motion: [1.0, 1.0, 1.0],
        });
    }
}

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::Holy { damage: 8 })]
}

pub fn defensive(caster: &Caster, _world: &mut World<'_>) -> Vec<Throw> {
    let level = caster.look[1].clamp(-1.0, 1.0).asin().to_degrees();
    (0..20_i32)
        .map(|n| Throw {
            shot: Shot::Holy { damage: 8 },
            offset: [f64::from(n * 18), level],
            life: 3,
            rise: WAIST - EYE,
        })
        .collect()
}

pub fn offensive_melee(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let [lx, ly, lz] = caster.look;
    let centre = [x + 2.0 * lx, y + EYE + 2.0 * ly, z + 2.0 * lz];
    let bodies = world.view.bodies(
        [centre[0] - 1.0, centre[1] - 0.5, centre[2] - 1.0],
        [centre[0] + 1.0, centre[1] + 1.5, centre[2] + 1.0],
    );
    hurt_holy(caster, world, &bodies);
    world.act(Act::Explode {
        at: centre,
        power: 1.0,
        breaks: false,
        by: None,
    });
    sparks(world, centre, 5);
}

pub fn environmental(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let bodies = world
        .view
        .bodies([x - 3.0, y - 3.0, z - 3.0], [x + 4.0, y + 5.0, z + 4.0]);
    hurt_holy(caster, world, &bodies);
    world.act(Act::Explode {
        at: caster.at,
        power: 2.0,
        breaks: false,
        by: None,
    });
    sparks(world, caster.at, 20);
}

fn hurt_holy(caster: &Caster, world: &mut World<'_>, bodies: &[Body]) {
    for body in bodies.iter().filter(|b| b.id != caster.body && living(b)) {
        let amount = if body.undead { 15.0 } else { 5.0 };
        world.act(Act::Hurt {
            body: body.id,
            amount,
            cause: "player",
            by: Some(caster.body),
        });
    }
}
