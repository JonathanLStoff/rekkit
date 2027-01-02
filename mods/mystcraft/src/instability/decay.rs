use super::tuning::{
    DECAY_BLACK_HEIGHT, DECAY_MIN, DECAY_PURPLE_CEILING, DECAY_ROLL, DECAY_WHITE_MIN,
    EXTRA_TICKS_PER_SECTION,
};
use super::{Action, Chunk, World, AIR};

pub const DECAY: &str = crate::blocks::unstable::DECAY_BLOCK;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    White,
    Black,
    Blue,
    Purple,
    Red,
}

pub fn kind_of(id: &str) -> Option<Kind> {
    Some(match id {
        "decay_white" => Kind::White,
        "decay_black" => Kind::Black,
        "decay_blue" => Kind::Blue,
        "decay_purple" => Kind::Purple,
        "decay_red" => Kind::Red,
        _ => return None,
    })
}

struct Basic {
    meta: u8,
    min: i32,
    max: Option<i32>,
}

fn basic(
    spec: Basic,
    x: i32,
    z: i32,
    world: &dyn World,
    random: &mut dyn FnMut(u32) -> u32,
) -> Action {
    let ceiling = match spec.max {
        Some(max) => max,
        None => {
            let surface = world.surface(x, z);
            if surface <= 1 {
                world.height_limit()
            } else {
                surface
            }
        }
    };
    let ceiling = ceiling.max(spec.min + 1);
    let y = random((ceiling - spec.min) as u32) as i32 + spec.min;
    Action::Place {
        pos: [x, y, z],
        block: DECAY.to_string(),
        meta: spec.meta,
    }
}

pub fn populate(
    kind: Kind,
    score: i32,
    origin: [i32; 2],
    world: &dyn World,
    random: &mut dyn FnMut(u32) -> u32,
    out: &mut Vec<Action>,
) {
    let roll = random(DECAY_ROLL) as i32 + 1;
    if roll >= score {
        return;
    }
    let x = origin[0] + random(16) as i32;
    let z = origin[1] + random(16) as i32;
    match kind {
        Kind::Black => {
            let mut y = random(DECAY_BLACK_HEIGHT) as i32;
            while y >= DECAY_MIN && {
                let id = world.block([x, y, z]);
                id == AIR || world.is_fluid(id)
            } {
                y -= 1;
            }
            if y < DECAY_MIN {
                return;
            }
            out.push(Action::Place {
                pos: [x, y, z],
                block: DECAY.to_string(),
                meta: 0,
            });
        }
        Kind::White => out.push(basic(
            Basic {
                meta: 6,
                min: DECAY_WHITE_MIN,
                max: None,
            },
            x,
            z,
            world,
            random,
        )),
        Kind::Blue => out.push(basic(
            Basic {
                meta: 3,
                min: DECAY_MIN,
                max: None,
            },
            x,
            z,
            world,
            random,
        )),
        Kind::Purple => out.push(basic(
            Basic {
                meta: 4,
                min: DECAY_MIN,
                max: Some(DECAY_PURPLE_CEILING),
            },
            x,
            z,
            world,
            random,
        )),
        Kind::Red => out.push(basic(
            Basic {
                meta: 1,
                min: DECAY_MIN,
                max: None,
            },
            x,
            z,
            world,
            random,
        )),
    }
}

pub fn extra_ticks(chunk: &Chunk, random: &mut dyn FnMut(u32) -> u32, out: &mut Vec<Action>) {
    super::random_ticks(chunk, EXTRA_TICKS_PER_SECTION, random, out);
}
