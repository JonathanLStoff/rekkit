use crate::spell::effect::SpellEffect;
use crate::spell::paradigm::Caster;
use crate::spell::tool::Parts;
use crate::world::{Act, Body, Class, World};

pub fn setup_default(effect: &SpellEffect, parts: &mut Parts) {
    parts
        .crit
        .insert("FrostCrit", f32::from(effect.levels.potency) * 0.5);
}

pub fn setup_offensive(effect: &SpellEffect, parts: &mut Parts) {
    parts
        .damage
        .insert("Sharpness", (f32::from(effect.levels.power) + 1.0) * 1.5);
    parts
        .crit
        .insert("SharpCrit", f32::from(effect.levels.potency));
}

pub fn setup_environmental(_effect: &SpellEffect, parts: &mut Parts) {
    parts.silk_touch = true;
}

pub fn hit_default(effect: &SpellEffect, _caster: &Caster, body: &Body, world: &mut World<'_>) {
    world.act(Act::Effect {
        body: body.id,
        id: "minecraft:slowness",
        ticks: 200,
        amplifier: i32::from(effect.levels.power),
    });
}

pub fn summon_defensive(effect: &SpellEffect, caster: &Caster, world: &mut World<'_>) {
    let power = i32::from(effect.levels.power);
    let horiz = f64::from(2 * power + 2);
    let vert = f64::from(3 * power + 2);
    let [x, y, z] = caster.at;
    let min = [x - horiz, y - vert, z - horiz];
    let max = [x + horiz, y + vert, z + horiz];
    for body in world.view.bodies(min, max) {
        if body.id != caster.body && matches!(body.class, Class::Player | Class::Mob) {
            world.act(Act::Effect {
                body: body.id,
                id: "minecraft:slowness",
                ticks: 200,
                amplifier: 2 * i32::from(effect.levels.potency),
            });
        }
    }
}
