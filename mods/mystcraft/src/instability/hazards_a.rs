use super::tuning::{
    LIGHTNING_CHANCE, LIGHTNING_STORM_CHANCE, METEOR_CHANCE, METEOR_DRIFT, METEOR_FALL_SPEED,
    METEOR_HEIGHT, VOLCANO_CHANCE,
};
use super::{column, gaussian, unit, Action, Chunk, World};

pub fn lightning(
    chunk: &Chunk,
    world: &dyn World,
    random: &mut dyn FnMut(u32) -> u32,
    out: &mut Vec<Action>,
) {
    let storming = world.raining() && world.thundering();
    if (storming && random(LIGHTNING_STORM_CHANCE) == 0) || random(LIGHTNING_CHANCE) == 0 {
        let (x, z) = column(chunk, random);
        out.push(Action::Strike {
            pos: [x, world.surface(x, z), z],
        });
    }
}

pub fn meteor(chunk: &Chunk, random: &mut dyn FnMut(u32) -> u32, out: &mut Vec<Action>) {
    if random(METEOR_CHANCE) != 0 {
        return;
    }
    let (x, z) = column(chunk, random);
    let velocity = [
        gaussian(random) * METEOR_DRIFT,
        -METEOR_FALL_SPEED - unit(random) * 2.0,
        gaussian(random) * METEOR_DRIFT,
    ];
    out.push(Action::Meteor {
        pos: [x as f32, METEOR_HEIGHT, z as f32],
        velocity,
    });
}

pub fn volcano(
    origin: [i32; 2],
    world: &dyn World,
    random: &mut dyn FnMut(u32) -> u32,
    out: &mut Vec<Action>,
) {
    if random(VOLCANO_CHANCE) != 0 {
        return;
    }
    let x = origin[0] + random(16) as i32 + 8;
    let z = origin[1] + random(16) as i32 + 8;
    out.push(Action::Volcano {
        pos: [x, world.surface(x, z) + 2, z],
    });
}
