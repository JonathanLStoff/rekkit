use std::ops::RangeInclusive;

use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::spell::projectile::MAX_AGE;
use crate::world::{Act, World};

pub mod earth_bender;
pub mod explosions;
pub mod fire_burst;
pub mod frozen_water;
pub mod holy_blast;
pub mod lightning_bolt;
pub mod teleport;
pub mod watery_grave;
pub mod wind_gust;

pub struct Throw {
    pub shot: Shot,
    pub offset: [f64; 2],
    pub life: u32,
    pub rise: f64,
}

impl Throw {
    pub fn ahead(shot: Shot) -> Self {
        Self {
            shot,
            offset: [0.0, 0.0],
            life: MAX_AGE,
            rise: 0.0,
        }
    }
}

pub const FIZZ: &str = "minecraft:block.fire.extinguish";

pub fn fizz(caster: &Caster, world: &mut World<'_>) {
    let pitch = 0.4_f32 / (world.view.random() as f32 * 0.4 + 0.8);
    world.act(Act::Sound {
        name: FIZZ,
        at: caster.at,
        volume: 0.5,
        pitch,
    });
}

pub fn fan(
    shot: Shot,
    yaw_steps: RangeInclusive<i32>,
    pitch_steps: RangeInclusive<i32>,
    yaw: f64,
    pitch: f64,
    life: u32,
) -> Vec<Throw> {
    let mut throws = Vec::new();
    for i in yaw_steps {
        for j in pitch_steps.clone() {
            throws.push(Throw {
                shot,
                offset: [f64::from(i) * yaw, f64::from(j) * pitch],
                life,
                rise: 0.0,
            });
        }
    }
    throws
}
