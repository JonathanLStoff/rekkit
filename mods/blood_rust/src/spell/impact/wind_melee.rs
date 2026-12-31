use super::{caster_body, centre, living, melee_hits, near, Strike};
use crate::world::{Act, Body, Class, World};

fn along(strike: &Strike<'_>, body: &Body, speed: f64, lift: f64) -> [f64; 3] {
    let [x, y, z] = strike.at;
    let [bx, by, bz] = body.pos;
    let (dx, dy, dz) = (bx - x, by - y, bz - z);
    let dist = (dx * dx + dy * dy + dz * dz).sqrt().sqrt().max(0.25);
    [
        speed * dx / dist,
        speed * (dy + lift) / dist,
        speed * dz / dist,
    ]
}

pub fn default(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let hits = melee_hits(strike, world, 4.0 + 2.0 * f64::from(potency));
    let speed = -(0.5 + 0.7 * f64::from(power));
    for body in hits
        .iter()
        .filter(|body| living(body))
        .take((potency + 1) as usize)
    {
        let motion = along(strike, body, speed, 0.0);
        world.act(Act::SetMotion {
            body: body.id,
            motion,
        });
    }
}

pub fn defensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let hits = melee_hits(strike, world, 2.0 + 0.3 * f64::from(potency));
    let lift = 0.5 + 0.5 * f64::from(power);
    for body in hits
        .iter()
        .filter(|body| body.class == Class::Mob)
        .take((potency + 1) as usize)
    {
        let motion = [body.motion[0], lift, body.motion[2]];
        world.act(Act::SetMotion {
            body: body.id,
            motion,
        });
    }
}

pub fn environmental(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let Some(caster) = caster_body(strike, world) else {
        return;
    };
    let [x, y, z] = centre(strike, f64::from(5 * power + 5));
    let radius = f64::from(5 * potency + 3);
    for item in near(
        world,
        [f64::from(x), f64::from(y), f64::from(z)],
        radius,
        radius,
    )
    .iter()
    .filter(|body| body.class == Class::Item)
    {
        world.act(Act::Collect {
            item: item.id,
            to: caster.pos,
        });
    }
}

pub fn offensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let hits = melee_hits(strike, world, 2.0 + 0.3 * f64::from(potency));
    let speed = 1.0 + f64::from(power);
    for body in hits
        .iter()
        .filter(|body| living(body))
        .take((potency + 1) as usize)
    {
        let motion = along(strike, body, speed, 0.5);
        world.act(Act::SetMotion {
            body: body.id,
            motion,
        });
    }
}
