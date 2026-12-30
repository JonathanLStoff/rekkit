use super::{block_at, cells_between, living, near, Strike, AIR};
use crate::world::{Act, World};

const HEALTH_BOOST: &str = "minecraft:health_boost";
const WEAKNESS: &str = "minecraft:weakness";
const HEAVY_HEART: &str = "blood_rust:heavy_heart";

pub(super) fn smash(id: &str) -> Option<&'static str> {
    match id {
        "minecraft:stone" => Some("minecraft:cobblestone"),
        "minecraft:cobblestone" => Some("minecraft:gravel"),
        "minecraft:gravel" => Some("minecraft:sand"),
        _ => None,
    }
}

pub fn default(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = block_at(strike.at);
    let floor = y - 1;
    let depth = 5 + 10 * potency;
    let map = cells_between(
        world,
        [x - power, floor - depth, z - power],
        [x + power, floor, z + power],
    );
    for i in -power..=power {
        for k in -power..=power {
            let top = [x + i, floor, z + k];
            if !map.get(&top).is_some_and(|cell| cell.id == AIR) {
                continue;
            }
            let below = (1..=depth).map(|d| [x + i, floor - d, z + k]).find(|pos| {
                map.get(pos)
                    .is_some_and(|cell| cell.id != AIR && !cell.fluid)
            });
            if let Some(b) = below {
                world.act(Act::Swap { a: top, b });
            }
        }
    }
}

pub fn offensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = block_at(strike.at);
    let depth = potency + 1;
    let map = cells_between(
        world,
        [x - power, y - depth, z - power],
        [x + power, y - 1, z + power],
    );
    for i in -power..=power {
        for j in -depth..0 {
            for k in -power..=power {
                let pos = [x + i, y + j, z + k];
                let roll = world.view.random() < 0.7;
                if let Some(id) = map
                    .get(&pos)
                    .and_then(|cell| smash(&cell.id))
                    .filter(|_| roll)
                {
                    world.set(pos, id);
                }
            }
        }
    }
}

pub fn defensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let Some(body) = strike.body else { return };
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let amplifier = 2 * potency + 1;
    let ticks = 1200 * (power + 1);
    world.act(Act::Effect {
        body,
        id: HEALTH_BOOST,
        ticks,
        amplifier,
    });
    world.act(Act::Effect {
        body,
        id: HEAVY_HEART,
        ticks,
        amplifier,
    });
}

pub fn environmental(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let radius = f64::from(2 * power) + 1.5;
    let ticks = power * 5 * 20 + 60;
    for other in near(world, strike.at, radius, radius) {
        if living(&other) {
            world.act(Act::Effect {
                body: other.id,
                id: WEAKNESS,
                ticks,
                amplifier: potency,
            });
        }
    }
}
