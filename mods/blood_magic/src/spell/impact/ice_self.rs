use super::{block_at, caster_body, cells_between, compass, living, near, Strike, AIR};
use crate::world::{Act, World};

const ICE: &str = "minecraft:ice";
const SLOWNESS: &str = "minecraft:slowness";
const ICE_CLOAK: &str = "blood_magic:ice_cloak";

pub fn default(strike: &Strike<'_>, world: &mut World<'_>) {
    let Some(me) = caster_body(strike, world) else {
        return;
    };
    let power = f64::from(strike.effect.levels.power);
    let [x, y, z] = block_at(strike.at);
    let [dx, _, dz] = me.motion;
    world.act(Act::SetMotion {
        body: me.id,
        motion: [dx, 0.4 * power + 0.75, dz],
    });
    for (pos, cell) in cells_between(world, [x, y, z], [x, y + 1, z]) {
        if cell.id == AIR {
            world.set(pos, ICE);
        }
    }
    world.act(Act::SetFall {
        body: me.id,
        distance: 0.0,
    });
}

pub fn offensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let Some(body) = strike.body else { return };
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let mut hit = 0;
    for other in near(
        world,
        strike.at,
        f64::from(power + 1),
        0.5 * f64::from(power) + 1.0,
    ) {
        if hit < power + 1 && other.id != body && living(&other) {
            world.act(Act::Effect {
                body: other.id,
                id: SLOWNESS,
                ticks: 60 * (1 + power),
                amplifier: potency,
            });
            hit += 1;
        }
    }
}

pub fn defensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let Some(body) = strike.body else { return };
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    world.act(Act::Effect {
        body,
        id: ICE_CLOAK,
        ticks: 300 * (2 * power + 1),
        amplifier: potency,
    });
}

pub fn environmental(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let (dx, dz) = compass(strike.look);
    let width = potency + 1;
    let length = 5 * power + 3;
    let [x, y, z] = block_at(strike.at);
    let y = y - 1;
    for i in -width..=width {
        for j in 0..length {
            let pos = [x + i * dz + j * dx, y, z + i * dx + j * dz];
            if cells_between(world, pos, pos)
                .get(&pos)
                .is_some_and(|cell| cell.id == AIR)
            {
                world.set(pos, ICE);
            }
        }
    }
}
