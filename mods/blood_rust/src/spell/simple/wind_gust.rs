use super::{fizz, Throw, FIZZ};
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Act, Body, Class, World};

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::WindGust { strength: 8 })]
}

pub const ENERGY: [u32; 4] = [300, 400, 300, 500];

const EYE: f64 = 1.62;
const PARTICLE: &str = "mobSpell";

fn living(body: &Body) -> bool {
    matches!(body.class, Class::Player | Class::Mob)
}

fn heading(look: [f64; 3]) -> [f64; 2] {
    let h = (look[0] * look[0] + look[2] * look[2]).sqrt();
    if h < 1e-12 {
        [0.0, 0.0]
    } else {
        [look[0] / h, look[2] / h]
    }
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

pub fn offensive_melee(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let [lx, ly, lz] = caster.look;
    let centre = [x + 3.0 * lx, y + EYE + 3.0 * ly, z + 3.0 * lz];
    let [dx, dz] = heading(caster.look);
    let bodies = world.view.bodies(
        [centre[0] - 1.0, centre[1] - 0.5, centre[2] - 1.0],
        [centre[0] + 1.0, centre[1] + 1.5, centre[2] + 1.0],
    );
    for body in bodies.iter().filter(|b| b.id != caster.body && living(b)) {
        world.act(Act::SetMotion {
            body: body.id,
            motion: [dx * 2.0, 2.0, dz * 2.0],
        });
    }
    puff(world, centre, 5);
}

pub fn defensive(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let pitch = 2.6_f32 + ((world.view.random() - world.view.random()) * 0.8) as f32;
    world.act(Act::Sound {
        name: FIZZ,
        at: [x + 0.5, y + 0.5, z + 0.5],
        volume: 0.5,
        pitch,
    });
    let [lx, ly, lz] = caster.look;
    world.act(Act::SetMotion {
        body: caster.body,
        motion: [lx * 5.0, ly * 5.0, lz * 5.0],
    });
    world.act(Act::SetFall {
        body: caster.body,
        distance: 0.0,
    });
    puff(world, caster.at, 8);
}

pub fn environmental(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let bodies = world
        .view
        .bodies([x - 3.0, y - 3.0, z - 3.0], [x + 4.0, y + 5.0, z + 4.0]);
    for body in bodies.iter().filter(|b| b.id != caster.body && living(b)) {
        let dx = body.pos[0] - x;
        let dy = body.pos[1] - y + 1.0;
        let dz = body.pos[2] - z;
        let distance = (dx * dx + dy * dy + dz * dz).sqrt();
        if distance > 0.0 {
            world.act(Act::SetMotion {
                body: body.id,
                motion: [
                    dx * 2.0 / distance,
                    dy * 2.0 / distance,
                    dz * 2.0 / distance,
                ],
            });
        }
    }
    puff(world, caster.at, 20);
}
