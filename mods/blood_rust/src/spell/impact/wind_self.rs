use super::{living, near, Strike};
use crate::world::{Act, Class, World};

const HEAVY_HEART: &str = "blood_rust:heavy_heart";

pub fn default(strike: &Strike<'_>, world: &mut World<'_>) {
    let Some(body) = strike.body else { return };
    world.act(Act::Extinguish { body });
    world.act(Act::SetFall {
        body,
        distance: 0.0,
    });
}

pub fn offensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let Some(body) = strike.body else { return };
    let power = f64::from(strike.effect.levels.power);
    let wanted = 1.5 + power * 0.4;
    let [x, y, z] = strike.look;
    world.act(Act::SetMotion {
        body,
        motion: [x * wanted, y * wanted, z * wanted],
    });
    world.act(Act::SetFall {
        body,
        distance: 0.0,
    });
}

pub fn defensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let potency = i32::from(strike.effect.levels.potency);
    let radius = 1.5 * f64::from(strike.effect.levels.power) + 1.5;
    for other in near(world, strike.at, radius, radius) {
        if strike.body != Some(other.id) && matches!(other.class, Class::Mob) {
            world.act(Act::Effect {
                body: other.id,
                id: HEAVY_HEART,
                ticks: 200,
                amplifier: potency,
            });
        }
    }
}

pub fn environmental(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = f64::from(strike.effect.levels.power);
    let potency = f64::from(strike.effect.levels.potency);
    let [px, py, pz] = strike.at;
    let center = [px, py - 0.7, pz];
    let radius = 1.5 * potency + 1.0;
    let wanted = 0.7 + 0.7 * power;
    for other in near(world, center, radius, radius) {
        if strike.body == Some(other.id) || !living(&other) {
            continue;
        }
        let [ox, oy, oz] = other.pos;
        let dist = ((ox - px).powi(2) + (oy - py).powi(2) + (oz - pz).powi(2))
            .sqrt()
            .sqrt()
            .max(0.25);
        let motion = [
            wanted * (ox - center[0]) / dist,
            wanted * (oy - center[1]) / dist,
            wanted * (oz - center[2]) / dist,
        ];
        world.act(Act::SetMotion {
            body: other.id,
            motion,
        });
    }
}
