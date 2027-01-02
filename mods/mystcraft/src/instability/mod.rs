pub mod decay;
pub mod hazards_a;
pub mod hazards_b;
pub mod player_status;
pub mod providers;
pub mod score;
pub mod selection;
pub mod tuning;

use crate::age::spec::Effect;

use player_status::{Audience, Status};
use tuning::ACCEL_TICKS_PER_SECTION;

pub const SECTIONS: usize = 8;
pub const AIR: &str = "air";

pub trait World {
    fn block(&self, pos: [i32; 3]) -> &str;
    fn surface(&self, x: i32, z: i32) -> i32;
    fn height_limit(&self) -> i32;
    fn is_fluid(&self, id: &str) -> bool;
    fn is_solid(&self, pos: [i32; 3]) -> bool;
    fn has_tile_entity(&self, pos: [i32; 3]) -> bool;
    fn tagged(&self, pos: [i32; 3], tag: &str) -> bool;
    fn raining(&self) -> bool;
    fn thundering(&self) -> bool;
}

pub struct Chunk {
    pub origin: [i32; 2],
    pub sections: [bool; SECTIONS],
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EntityEffect {
    Ignite {
        seconds: i32,
    },
    Apply {
        status: Status,
        duration: i32,
        amplifier: i32,
        audience: Audience,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Place {
        pos: [i32; 3],
        block: String,
        meta: u8,
    },
    RandomTick {
        pos: [i32; 3],
    },
    Explode {
        pos: [i32; 3],
        power: f32,
        fire: bool,
        breaks: bool,
    },
    Strike {
        pos: [i32; 3],
    },
    Meteor {
        pos: [f32; 3],
        velocity: [f32; 3],
    },
    Volcano {
        pos: [i32; 3],
    },
    OnRandomEntity {
        effect: EntityEffect,
        require_sky: bool,
        origin: [i32; 2],
    },
}

pub fn column(chunk: &Chunk, random: &mut dyn FnMut(u32) -> u32) -> (i32, i32) {
    let x = chunk.origin[0] + random(16) as i32;
    let z = chunk.origin[1] + random(16) as i32;
    (x, z)
}

pub fn unit(random: &mut dyn FnMut(u32) -> u32) -> f32 {
    random(10_000) as f32 / 10_000.0
}

pub fn gaussian(random: &mut dyn FnMut(u32) -> u32) -> f32 {
    let u1 = unit(random).max(1e-4);
    let u2 = unit(random);
    (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
}

pub fn random_ticks(
    chunk: &Chunk,
    per_section: u32,
    random: &mut dyn FnMut(u32) -> u32,
    out: &mut Vec<Action>,
) {
    for (section, filled) in chunk.sections.iter().enumerate() {
        if !*filled {
            continue;
        }
        for _ in 0..per_section {
            let x = chunk.origin[0] + random(16) as i32;
            let z = chunk.origin[1] + random(16) as i32;
            let y = random(16) as i32 + 16 * section as i32;
            out.push(Action::RandomTick { pos: [x, y, z] });
        }
    }
}

pub fn tick(
    effects: &[Effect],
    world: &dyn World,
    chunk: &Chunk,
    random: &mut dyn FnMut(u32) -> u32,
) -> Vec<Action> {
    let mut out = Vec::new();
    for effect in effects {
        match effect {
            Effect::Accelerated => random_ticks(chunk, ACCEL_TICKS_PER_SECTION, random, &mut out),
            Effect::Lightning { .. } => hazards_a::lightning(chunk, world, random, &mut out),
            Effect::Meteors => hazards_a::meteor(chunk, random, &mut out),
            Effect::Explosions => hazards_b::explosion(chunk, random, &mut out),
            Effect::Scorch { level } => hazards_b::scorched(*level, chunk, random, &mut out),
            Effect::Potion { potion, level } => {
                if let Some(spec) = player_status::for_potion(potion, *level) {
                    player_status::tick(&spec, chunk, &mut out);
                }
            }
            Effect::Provider { id, level } => {
                provider_tick(id, *level, world, chunk, random, &mut out)
            }
        }
    }
    out
}

fn provider_tick(
    id: &str,
    level: i32,
    world: &dyn World,
    chunk: &Chunk,
    random: &mut dyn FnMut(u32) -> u32,
    out: &mut Vec<Action>,
) {
    match id {
        "lightning" => {
            for _ in 0..level {
                hazards_a::lightning(chunk, world, random, out);
            }
        }
        "meteor" => {
            for _ in 0..level {
                hazards_a::meteor(chunk, random, out);
            }
        }
        "explosion" => {
            for _ in 0..level {
                hazards_b::explosion(chunk, random, out);
            }
        }
        "crumble" => {
            for _ in 0..level {
                hazards_b::crumble(chunk, world, random, out);
            }
        }
        "erosion" => {
            for _ in 0..level {
                hazards_b::erosion(chunk, world, random, out);
            }
        }
        "scorched" => hazards_b::scorched(level, chunk, random, out),
        "decay_white" => decay::extra_ticks(chunk, random, out),
        _ => {
            if let Some(spec) = player_status::for_provider(id, level) {
                player_status::tick(&spec, chunk, out);
            }
        }
    }
}

pub fn populate(
    effects: &[Effect],
    score: i32,
    world: &dyn World,
    chunk: &Chunk,
    random: &mut dyn FnMut(u32) -> u32,
) -> Vec<Action> {
    let mut out = Vec::new();
    for effect in effects {
        if let Effect::Provider { id, level } = effect {
            for _ in 0..*level {
                if let Some(kind) = decay::kind_of(id) {
                    decay::populate(kind, score, chunk.origin, world, random, &mut out);
                } else if id.as_str() == "volcano" {
                    hazards_a::volcano(chunk.origin, world, random, &mut out);
                }
            }
        }
    }
    out
}
