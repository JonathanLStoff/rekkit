use crate::config::Config;
use crate::network::{Payment, SoulNetwork};
use crate::world::{Act, Body, MobEffect, Owner, Pos, World};

const WATER: &str = "minecraft:water";
const COAL_BLOCK: &str = "minecraft:coal_block";
const LAPIS_BLOCK: &str = "minecraft:lapis_block";
const BEDROCK: &str = "minecraft:bedrock";
const FIRE_RESISTANCE: &str = "minecraft:fire_resistance";
const STRENGTH: &str = "minecraft:strength";
const RESISTANCE: &str = "minecraft:resistance";

const STORM_TICKS: i32 = 6000;

fn lightning(world: &mut World, [x, y, z]: Pos) {
    let at = [f64::from(x), f64::from(y) + 2.0, f64::from(z)];
    world.act(Act::Lightning { at });
}

pub fn click(
    world: &mut World,
    net: &mut SoulNetwork,
    config: &Config,
    pos: Pos,
    above: &str,
    payer: Option<Owner>,
    clicker: Option<&Body>,
) -> (bool, f32) {
    let (cost, returns, name) = match above {
        WATER => (config.weak_ritual_cost_thunderstorm, true, "Thunderstorm"),
        COAL_BLOCK => (config.weak_ritual_cost_zombie, true, "Zombie"),
        LAPIS_BLOCK => (config.weak_ritual_cost_night, false, "Night"),
        BEDROCK => (config.weak_ritual_cost_resistance, false, "Resistance"),
        _ => return (false, 0.0),
    };
    if config
        .weak_ritual_blacklist
        .get(name)
        .is_some_and(|off| *off)
    {
        return (false, 0.0);
    }
    let hurt = payer.map_or(0.0, |owner| match net.syphon_or_hurt(owner, cost) {
        Payment::Paid => 0.0,
        Payment::Hurt { amount } => amount,
    });
    match above {
        WATER => {
            lightning(world, pos);
            world.act(Act::Thunderstorm { ticks: STORM_TICKS });
        }
        LAPIS_BLOCK => {
            lightning(world, pos);
            let time = world.day_time() / 24000 * 24000 + 13800;
            world.act(Act::SetDayTime { time });
        }
        COAL_BLOCK => {
            let [x, y, z] = pos;
            let at = [f64::from(x) + 0.5, f64::from(y) + 2.0, f64::from(z) + 0.5];
            world.act(Act::Spawn {
                kind: "minecraft:zombie",
                at,
                effects: vec![
                    MobEffect {
                        id: FIRE_RESISTANCE,
                        ticks: 2000,
                        amplifier: 0,
                    },
                    MobEffect {
                        id: STRENGTH,
                        ticks: 20000,
                        amplifier: 7,
                    },
                    MobEffect {
                        id: RESISTANCE,
                        ticks: 20000,
                        amplifier: 3,
                    },
                ],
            });
            lightning(world, pos);
        }
        _ => {
            lightning(world, pos);
            if let Some(body) = clicker {
                world.act(Act::Effect {
                    body: body.id,
                    id: RESISTANCE,
                    ticks: 1200,
                    amplifier: 1,
                });
            }
        }
    }
    (returns, hurt)
}
