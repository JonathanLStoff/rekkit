use super::{living, near};
use crate::spell::projectile::{Hit, Tick};
use crate::world::{Act, Class, World};

const HEAVY_HEART: &str = "blood_magic:heavy_heart";

pub fn default(hit: &Hit<'_>, world: &mut World<'_>) {
    let Some(body) = hit.body else { return };
    world.act(Act::SetMotion {
        body: body.id,
        motion: [hit.motion[0], body.motion[1], hit.motion[2]],
    });
}

pub fn offensive(hit: &Hit<'_>, world: &mut World<'_>) {
    let Some(body) = hit.body else { return };
    if !living(body) {
        return;
    }
    let power = i32::from(hit.effect.levels.power);
    let potency = i32::from(hit.effect.levels.potency);
    let ticks = if potency == 0 {
        100 * (2 * power + 1)
    } else {
        0
    };
    if ticks > 0 {
        world.act(Act::Effect {
            body: body.id,
            id: HEAVY_HEART,
            ticks,
            amplifier: potency,
        });
    }
}

pub fn environmental(tick: &Tick<'_>, world: &mut World<'_>) -> u32 {
    let Some(shooter) = tick.shooter else {
        return 0;
    };
    if !shooter.player {
        return 0;
    }
    let horiz = f64::from(tick.effect.levels.power) + 1.0;
    let vert = f64::from(tick.effect.levels.potency) + 1.0;
    for body in near(world, tick.pos, horiz, vert) {
        if matches!(body.class, Class::Item) {
            world.act(Act::Collect {
                item: body.id,
                to: shooter.pos,
            });
        }
    }
    0
}
