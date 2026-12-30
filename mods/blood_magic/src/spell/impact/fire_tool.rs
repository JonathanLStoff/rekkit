use crate::spell::effect::SpellEffect;
use crate::spell::paradigm::Caster;
use crate::spell::tool::{Dig, Parts};
use crate::world::{Act, Body, World};

const LAVA: &str = "minecraft:lava";

pub fn setup_defensive(effect: &SpellEffect, parts: &mut Parts) {
    parts
        .crit
        .insert("defFire", f32::from(effect.levels.potency));
    parts
        .duration
        .insert("defFire", 1200 * i32::from(effect.levels.power));
}

pub fn hit_offensive(effect: &SpellEffect, _caster: &Caster, body: &Body, world: &mut World<'_>) {
    let seconds = 3 + 4 * u32::from(effect.levels.power);
    world.act(Act::Ignite {
        body: body.id,
        seconds,
    });
}

pub fn magma(effect: &SpellEffect, dig: &Dig<'_>, world: &mut World<'_>) -> u32 {
    let power = i32::from(effect.levels.power);
    let chance = 0.35 + 0.15 * f64::from(effect.levels.potency);
    let cost = (250.0
        * (1.0 - 0.1 * f64::from(power))
        * 0.85_f64.powi(i32::from(effect.levels.cost))) as u32;
    let [x, y, z] = dig.at;
    let (ox, oz) = match dig.side {
        4 => (-1, 0),
        5 => (1, 0),
        2 => (0, -1),
        3 => (0, 1),
        _ => (0, 0),
    };
    let mut spent = 0;
    for i in -power..=power {
        for j in -power..=power {
            for k in -power..=power {
                if world.view.random() > chance {
                    continue;
                }
                if !world.budget.spend_cell() {
                    return spent;
                }
                let pos = [x + i - ox, y + j, z + k - oz];
                if pos == dig.at {
                    continue;
                }
                let Some(cell) = world.view.block(pos) else {
                    continue;
                };
                let stone = matches!(
                    cell.id.as_str(),
                    "minecraft:gravel" | "minecraft:stone" | "minecraft:cobblestone"
                );
                if stone && world.set(pos, LAVA) {
                    spent += cost;
                }
            }
        }
    }
    spent
}
