use super::{fizz, Throw};
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Act, World};

pub const ENERGY: [u32; 4] = [400, 500, 1900, 1500];

const EYE: f64 = 1.62;

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::Explosion {
        damage: 6,
        env_damage: true,
    })]
}

pub fn offensive_melee(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let [lx, ly, lz] = caster.look;
    world.act(Act::Explode {
        at: [x + 4.0 * lx, y + EYE + 4.0 * ly, z + 4.0 * lz],
        power: 3.0,
        breaks: true,
        by: None,
    });
}

pub fn defensive(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    world.act(Act::Explode {
        at: [x, y + EYE, z],
        power: 4.0,
        breaks: false,
        by: None,
    });
}

pub fn environmental(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    for i in (0..360).step_by(36) {
        let step = f64::from(i);
        world.act(Act::Explode {
            at: [x + step.cos() * 3.0, y, z + step.sin() * 3.0],
            power: 2.0,
            breaks: true,
            by: None,
        });
    }
}
