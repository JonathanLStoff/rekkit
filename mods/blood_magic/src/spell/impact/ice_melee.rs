use super::{block_at, cells_round, compass, melee_hits, Strike, AIR};
use crate::world::{Act, Pos, World};

const ICE: &str = "minecraft:ice";
const SNOWBALL: &str = "minecraft:snowball";

pub fn default(strike: &Strike<'_>, world: &mut World<'_>) {
    let potency = i32::from(strike.effect.levels.potency);
    let hits = melee_hits(strike, world, 2.0 + 0.3 * f64::from(potency));
    for body in hits.iter().take((potency + 1) as usize) {
        world.act(Act::ShortenInvulnerable {
            body: body.id,
            ticks: potency + 1,
        });
    }
}

pub fn environmental(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let hits = melee_hits(strike, world, 2.0);
    for body in hits.iter().take((potency + 1) as usize) {
        for _ in 0..=power {
            let rx = (world.view.random() - world.view.random()) * 3.0;
            let ry = -world.view.random() * 3.0;
            let rz = (world.view.random() - world.view.random()) * 3.0;
            let [x, y, z] = body.pos;
            world.act(Act::Launch {
                kind: SNOWBALL,
                at: [x - 3.0 * rx, y - 3.0 * ry, z - 3.0 * rz],
                motion: [rx, ry, rz],
            });
        }
    }
}

pub fn offensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let hits = melee_hits(strike, world, 2.0);
    for body in hits.iter().take((potency + 1) as usize) {
        let [x, y, z] = block_at(body.pos);
        let lift = 0.3 * f64::from(power) + 0.9;
        world.act(Act::SetMotion {
            body: body.id,
            motion: [body.motion[0], lift, body.motion[2]],
        });
        world.act(Act::SetFall {
            body: body.id,
            distance: 0.0,
        });
        let poses = [[x, y, z], [x, y + 1, z]];
        let cells = cells_round(world, &poses);
        for pos in poses {
            if cells.get(&pos).is_some_and(|cell| cell.id == AIR) {
                world.set(pos, ICE);
            }
        }
    }
}

pub fn defensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let (dx, dz) = compass(strike.look);
    let range = potency + 1;
    let [x, y, z] = block_at(strike.at);
    let (x0, z0) = (x + range * dx, z + range * dz);
    let mut poses: Vec<Pos> = Vec::new();
    for i in -power..=power {
        for j in 0..power + 2 {
            poses.push([x0 + i * dz, y + j, z0 + i * dx]);
        }
    }
    let cells = cells_round(world, &poses);
    for pos in poses {
        if cells.get(&pos).is_some_and(|cell| cell.id == AIR) {
            world.set(pos, ICE);
        }
    }
}
