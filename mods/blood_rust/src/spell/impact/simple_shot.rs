use super::{cells_between, living, AIR};
use crate::spell::projectile::gauss;
use crate::spell::simple::teleport::teleport_randomly;
use crate::world::{Act, Body, Pos, World};

const FIRE: &str = "minecraft:fire";

const BLOOD_LIGHT: &str = "blood_rust:blood_light";

const CAUSE: &str = "player";

const EXPLOSION: f32 = 2.0;
const ENERGY_BLAST: f32 = 0.1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    Fire { damage: u32 },

    Ice { damage: u32 },

    WindGust { strength: u32 },

    LightningBolt { damage: u32, lightning: bool },

    Holy { damage: u32 },

    Explosion { damage: u32, env_damage: bool },

    Mud { damage: u32, blind: bool },

    Water { damage: u32 },

    Teleport,

    TeleportOther,

    BloodLight,

    EnergyBlast { damage: u32 },

    BazookaMain,

    BazookaShard { bounces: u32 },
}

#[derive(Debug, Clone, Copy)]
pub struct Blow {
    pub motion: [f64; 3],

    pub from: [f64; 3],

    pub mover: Option<u32>,

    pub shooter: u32,
}

impl Shot {
    pub fn gravity(self) -> f64 {
        0.0
    }
}

fn spot(at: [f64; 3]) -> Pos {
    [at[0] as i32, at[1].floor() as i32, at[2] as i32]
}

fn is_air(world: &mut World<'_>, pos: Pos) -> bool {
    cells_between(world, pos, pos)
        .get(&pos)
        .is_some_and(|cell| cell.id == AIR)
}

fn ignite_air(world: &mut World<'_>, pos: Pos) {
    if is_air(world, pos) {
        world.set(pos, FIRE);
    }
}

fn fire_round(world: &mut World<'_>, centre: Pos) {
    let [x, y, z] = centre;
    for (pos, cell) in cells_between(world, [x - 1, y - 1, z - 1], [x + 1, y + 1, z + 1]) {
        if cell.id == AIR {
            world.set(pos, FIRE);
        }
    }
}

fn hurt(world: &mut World<'_>, body: u32, amount: u32, by: u32) {
    world.act(Act::Hurt {
        body,
        amount: amount as f32,
        cause: CAUSE,
        by: Some(by),
    });
}

fn explode(world: &mut World<'_>, at: [f64; 3], power: f32, breaks: bool, by: Option<u32>) {
    world.act(Act::Explode {
        at,
        power,
        breaks,
        by,
    });
}

fn scattered(motion: [f64; 3], world: &mut World<'_>, draw: fn(&mut World<'_>) -> f64) -> [f64; 3] {
    motion.map(|m| m + m * draw(world) / 4.0)
}

const MUD: [f64; 3] = [0.5, 0.297, 0.0664];

pub(crate) fn fired(shot: Shot, at: [f64; 3], motion: [f64; 3], world: &mut World<'_>) {
    let trail = match shot {
        Shot::EnergyBlast { .. } | Shot::Fire { .. } | Shot::BloodLight => "flame",
        Shot::Ice { .. } | Shot::Explosion { .. } => "poof",
        Shot::Holy { .. }
        | Shot::WindGust { .. }
        | Shot::LightningBolt { .. }
        | Shot::Mud { .. } => "mobSpell",
        Shot::Water { .. } | Shot::Teleport | Shot::TeleportOther => "portal",
        Shot::BazookaMain | Shot::BazookaShard { .. } => return,
    };
    for _ in 0..3 {
        let near = at.map(|v| v + (world.view.random() - 0.5) * 0.1);
        world.act(Act::Particles {
            name: "mobSpell",
            at: near,
            motion: [0.5; 3],
        });
        let motion = match (shot, trail) {
            (Shot::Mud { .. }, _) => MUD,
            (_, "mobSpell") => [1.0; 3],
            (_, "portal") => motion.map(|m| -m),
            _ => scattered(motion, world, |world| world.view.random() - 0.5),
        };
        world.act(Act::Particles {
            name: trail,
            at,
            motion,
        });
    }
}

fn give(world: &mut World<'_>, body: u32, id: &'static str, ticks: i32, amplifier: i32) {
    world.act(Act::Effect {
        body,
        id,
        ticks,
        amplifier,
    });
}

pub fn hit(shot: Shot, at: [f64; 3], body: Option<&Body>, blow: Blow, world: &mut World<'_>) {
    if body.is_some() {
        hit_sparks(at, blow.motion, world);
    }
    match (shot, body) {
        (Shot::Teleport, Some(body)) if !living(body) => {}
        (Shot::Teleport, _) => teleport(blow, world),
        (Shot::TeleportOther, Some(body)) if living(body) => {
            teleport_randomly(world, body.id, body.pos, body.size, 64.0);
        }
        (Shot::WindGust { strength }, Some(body)) if living(body) => {
            let [x, _, z] = blow.motion.map(|v| v * 0.25 * f64::from(strength));
            world.act(Act::SetMotion {
                body: body.id,
                motion: [x, 1.5, z],
            });
        }
        (_, Some(body)) => body_hit(shot, at, body, blow, world),
        (_, None) => tile_hit(shot, at, blow, world),
    }
}

fn hit_sparks(at: [f64; 3], motion: [f64; 3], world: &mut World<'_>) {
    for _ in 0..8 {
        let motion = scattered(motion, world, |world| gauss(&mut || world.view.random()));
        world.act(Act::Particles {
            name: "enchanted_hit",
            at,
            motion,
        });
    }
}

fn teleport(blow: Blow, world: &mut World<'_>) {
    let Some(body) = blow.mover else {
        return;
    };
    let [x, y, z] = blow.from;
    let mut loaded = false;
    for down in [0.0, 0.5, 1.0, 1.5] {
        let to = [x, y - down, z];
        let lo: Pos = [x - 0.3, to[1], z - 0.3].map(|v| v.floor() as i32);
        let hi: Pos = [x + 0.3, to[1] + 1.8, z + 0.3].map(|v| v.floor() as i32);
        let cells = cells_between(world, lo, hi);
        let wanted: i32 = (0..3).map(|a| hi[a] - lo[a] + 1).product();
        let whole = cells.len() == wanted as usize;
        loaded |= whole;
        let clear = whole
            && cells
                .values()
                .all(|c| c.id == AIR || (c.replaceable && !c.fluid));
        if clear {
            world.act(Act::Teleport { body, to });
            return;
        }
    }
    if loaded {
        world.act(Act::Teleport {
            body,
            to: blow.from,
        });
    }
}

fn tile_hit(shot: Shot, at: [f64; 3], blow: Blow, world: &mut World<'_>) {
    match shot {
        Shot::Fire { .. } => fire_round(world, spot(blow.from)),
        Shot::LightningBolt {
            lightning: true, ..
        } => {
            world.act(Act::Lightning { at: blow.from });
        }
        Shot::Explosion { env_damage, .. } => {
            explode(world, blow.from, EXPLOSION, env_damage, None);
        }
        Shot::EnergyBlast { .. } => {
            explode(world, blow.from, ENERGY_BLAST, true, Some(blow.shooter));
        }
        Shot::BloodLight => {
            let pos = spot(at);
            if is_air(world, pos) {
                world.set(pos, BLOOD_LIGHT);
            }
        }
        _ => {}
    }
}

fn body_hit(shot: Shot, at: [f64; 3], body: &Body, blow: Blow, world: &mut World<'_>) {
    let by = blow.shooter;
    let id = body.id;
    let is_living = living(body);
    match shot {
        Shot::Fire { damage } => {
            if is_living {
                world.act(Act::Ignite {
                    body: id,
                    seconds: 10 * damage,
                });
                if body.effect("fire_resistance").is_none() && !body.fire_immune {
                    hurt(world, id, damage, by);
                    world.act(Act::ShortenInvulnerable {
                        body: id,
                        ticks: i32::MAX,
                    });
                } else {
                    hurt(world, id, 1, by);
                }
            }
            ignite_air(world, spot(at));
        }
        Shot::Ice { damage } => {
            if is_living {
                let (times, ticks, amplifier) = if body.fire_immune {
                    (2, 200, 2)
                } else {
                    (1, 100, 1)
                };
                hurt(world, id, times * damage, by);
                give(world, id, "minecraft:slowness", ticks, amplifier);
            }
        }
        Shot::LightningBolt { damage, lightning } => {
            if is_living {
                if lightning {
                    world.act(Act::Lightning { at: body.pos });
                } else {
                    hurt(world, id, damage, by);
                }
            }
        }
        Shot::Holy { damage } => {
            if is_living {
                let amount = if body.undead { 2 * damage } else { damage };
                hurt(world, id, amount, by);
            }
        }
        Shot::Explosion { damage, env_damage } => {
            if is_living {
                hurt(world, id, damage, by);
            }

            explode(world, at, EXPLOSION, env_damage, None);
        }
        Shot::EnergyBlast { damage } => {
            if is_living {
                give(world, id, "minecraft:weakness", 60, 2);
            }
            hurt(world, id, damage, by);
            explode(world, at, ENERGY_BLAST, true, Some(by));
        }
        Shot::Mud { damage, blind } => {
            if is_living {
                if blind {
                    give(world, id, "minecraft:blindness", 100, 0);
                } else {
                    give(world, id, "minecraft:slowness", 100, 2);
                }
                hurt(world, id, damage, by);
            }
        }
        Shot::Water { damage } => {
            if is_living {
                let (times, amplifier) = if body.fire_immune { (2, 1) } else { (1, 0) };
                hurt(world, id, times * damage, by);
                give(world, id, "drowning", 80, amplifier);
            }
        }
        Shot::BloodLight => {
            if is_living {
                hurt(world, id, 1, by);
            }
            ignite_air(world, spot(at));
        }

        Shot::WindGust { .. }
        | Shot::Teleport
        | Shot::TeleportOther
        | Shot::BazookaMain
        | Shot::BazookaShard { .. } => {}
    }
}
