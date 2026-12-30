use super::{fizz, Throw};
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Act, World};

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::LightningBolt {
        damage: 8,
        lightning: false,
    })]
}

pub fn environmental(_caster: &Caster, _world: &mut World<'_>) -> Vec<Throw> {
    vec![Throw::ahead(Shot::LightningBolt {
        damage: 8,
        lightning: true,
    })]
}

pub const ENERGY: [u32; 4] = [75, 200, 700, 700];

const STORM_TICKS: i32 = 6000;
const PARTICLE: &str = "mobSpell";

fn next_int(world: &mut World<'_>, bound: u32) -> u32 {
    (world.view.random() * f64::from(bound)) as u32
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

pub fn offensive_melee(caster: &Caster, world: &mut World<'_>) {
    world.act(Act::Thunderstorm { ticks: STORM_TICKS });
    sparks(world, caster.at, 5);
}

pub fn defensive(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    for _ in 0..5 {
        let at = [
            x + f64::from(next_int(world, 64)) - 32.0,
            y + f64::from(next_int(world, 8)) - 8.0,
            z + f64::from(next_int(world, 64)) - 32.0,
        ];
        world.act(Act::Lightning { at });
    }
    sparks(world, caster.at, 8);
}
