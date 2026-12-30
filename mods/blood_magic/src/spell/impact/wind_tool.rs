use crate::spell::effect::SpellEffect;
use crate::spell::paradigm::Caster;
use crate::spell::tool::{set_tier, Dig, Parts};
use crate::world::{Act, Body, Class, World};

pub fn setup_default(effect: &SpellEffect, parts: &mut Parts) {
    set_tier(parts, 2, effect);
}

pub fn hit_defensive(effect: &SpellEffect, caster: &Caster, body: &Body, world: &mut World<'_>) {
    let [look_x, _, look_z] = caster.look;
    let velocity = 0.5 * (1.0 + 0.8 * f64::from(effect.levels.power));
    let ratio = 0.1 + 0.3 * f64::from(effect.levels.potency);
    world.act(Act::Push {
        body: body.id,
        motion: [look_x * velocity, velocity * ratio, look_z * velocity],
    });
}

pub fn hit_offensive(effect: &SpellEffect, _caster: &Caster, body: &Body, world: &mut World<'_>) {
    let power = i32::from(effect.levels.power);
    let potency = i32::from(effect.levels.potency);
    let ticks = if potency == 0 {
        100 * (2 * power + 1)
    } else {
        0
    };
    if ticks > 0 {
        world.act(Act::Effect {
            body: body.id,
            id: "blood_magic:heavy_heart",
            ticks,
            amplifier: potency,
        });
    }
}

pub fn collect(effect: &SpellEffect, dig: &Dig<'_>, world: &mut World<'_>) -> u32 {
    let power = i32::from(effect.levels.power);
    let range = 0.5 + f64::from((power * power + power) / 2);
    let [x, y, z] = dig.at;
    let centre = [f64::from(x) + 0.5, f64::from(y) + 0.5, f64::from(z) + 0.5];
    for body in world
        .view
        .bodies(centre.map(|c| c - range), centre.map(|c| c + range))
    {
        if body.class == Class::Item {
            world.act(Act::Collect {
                item: body.id,
                to: dig.caster.at,
            });
        }
    }
    0
}
