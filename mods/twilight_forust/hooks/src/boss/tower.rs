use super::{distance_sqr, leash_home, open_bar, stored_home, sync_bar, sync_viewers};
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

const NAME: &str = "Ur-Ghast";
const MAX_HEALTH: f32 = 30.0;
const LEASH: [f64; 3] = [64.0, 64.0, 64.0];
const SIGHT_SQR: f64 = 32.0 * 32.0;
const MOAN: &str = "minecraft:entity.ghast.ambient";
const CHARGE: &str = "minecraft:entity.ghast.warn";
const MOAN_EVERY: u32 = 120;
const CHARGE_AT: i32 = 10;
const AGGRO_TICKS: u32 = 20;
const FIRE_AT: i32 = 20;
const FIRE_RESET: i32 = -40;
const CALM_ODDS: u32 = 6;
const WANDER_SPEED: f64 = 0.1;
const WANDER_RADIUS: f64 = 16.0;
const FIREBALL: &str = "minecraft:fireball";
const FIREBALL_SPEED: f64 = 1.0;
const TARGET_HEIGHT: f64 = 0.9;

#[derive(Clone, Copy)]
pub(crate) struct Shape {
    half_height: f64,
    lead: f64,
    boss: bool,
}

pub(crate) const BOSS: Shape = Shape {
    half_height: 12.0,
    lead: 8.5,
    boss: true,
};

pub(crate) const LESSER: Shape = Shape {
    half_height: 0.75,
    lead: 0.5,
    boss: false,
};

#[derive(Clone, Copy, Default)]
struct Flight {
    wander: Option<[f64; 3]>,
    left: u32,
    charge: i32,
    aggro: u32,
    tick: u32,
}

static FLIGHT: Mutex<Option<HashMap<u32, Flight>>> = Mutex::new(None);

pub(super) fn clear() {
    if let Ok(mut m) = FLIGHT.lock() {
        *m = None;
    }
}

fn flight_get(id: u32) -> Flight {
    FLIGHT
        .lock()
        .ok()
        .and_then(|mut map| map.get_or_insert_with(HashMap::new).get(&id).copied())
        .unwrap_or_default()
}

fn flight_put(id: u32, flight: Flight) {
    if let Ok(mut map) = FLIGHT.lock() {
        map.get_or_insert_with(HashMap::new).insert(id, flight);
    }
}

fn roll(seed: u32, range: u32) -> u32 {
    (seed.wrapping_mul(2_654_435_761) >> 8) % range.max(1)
}

fn nearest(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    here: [f64; 3],
) -> Option<[f64; 3]> {
    let mut best: Option<[f64; 3]> = None;
    for player in level.online_players(host).unwrap_or_default() {
        let target = player.entity();
        let Some(at) = target.position(host) else {
            continue;
        };
        if distance_sqr(at, here) > SIGHT_SQR {
            continue;
        }
        if host
            .living(entity)
            .and_then(|living| living.has_line_of_sight(host, target))
            != Some(true)
        {
            continue;
        }
        if best.is_none_or(|b| distance_sqr(at, here) < distance_sqr(b, here)) {
            best = Some(at);
        }
    }
    best
}

fn summon(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], kind: &str) -> Option<u32> {
    host.summon(level.dimension_id(), kind, at, Compound::default())
}

pub(super) fn tick(host: &mut dyn ServerHost, id: u32) {
    drive(host, id, BOSS);
}

pub(crate) fn lesser_tick(host: &mut dyn ServerHost, id: u32) {
    drive(host, id, LESSER);
}

fn drive(host: &mut dyn ServerHost, id: u32, shape: Shape) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(here) = entity.position(host) else {
        return;
    };
    let home = stored_home(host, entity, here);
    let level = entity.level(host);
    if level.is_some_and(|level| level.difficulty(host) == Some("peaceful")) {
        entity.discard(host);
        return;
    }
    if shape.boss {
        open_bar(host, id, NAME, MAX_HEALTH);
        let health = host
            .living(entity)
            .and_then(|living| living.health(host))
            .unwrap_or(MAX_HEALTH);
        sync_bar(host, id, health);
        if let Some(level) = level {
            sync_viewers(host, id, level, here);
        }
    }
    let mut flight = flight_get(id);
    flight.tick = flight.tick.wrapping_add(1);
    if leash_home(host, entity, home, here, LEASH) {
        flight.wander = None;
    }
    let target = level.and_then(|level| nearest(host, level, entity, here));
    match target {
        Some(at) => {
            entity.set_velocity(host, [0.0; 3]);
            flight.aggro = (flight.aggro + 1).min(AGGRO_TICKS);
            if let Some(level) = level.filter(|_| flight.tick.is_multiple_of(MOAN_EVERY)) {
                level.play_sound(host, MOAN, here, SoundSource::Hostile, 10.0, 1.0);
            }
            if flight.aggro == AGGRO_TICKS {
                flight.charge += 1;
                if let Some(level) = level.filter(|_| flight.charge == CHARGE_AT) {
                    level.play_sound(host, CHARGE, here, SoundSource::Hostile, 10.0, 1.0);
                }
                if flight.charge == FIRE_AT {
                    flight.charge = FIRE_RESET;
                    fire(host, entity, here, at, shape);
                    if roll(flight.tick ^ id, CALM_ODDS) == 0 {
                        flight.aggro = 0;
                    }
                }
            } else {
                flight.charge -= flight.charge.signum();
            }
        }
        None => {
            flight.aggro = 0;
            flight.charge -= flight.charge.signum();
            wander(host, entity, here, home, &mut flight, id);
        }
    }
    flight_put(id, flight);
}

fn wander(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    here: [f64; 3],
    home: [f64; 3],
    flight: &mut Flight,
    id: u32,
) {
    if flight.left == 0 || flight.wander.is_none() {
        flight.left = 20 + roll(flight.tick ^ id, 19);
        let offset = |axis: u32| {
            let seed = flight.tick.wrapping_mul(31).wrapping_add(axis);
            f64::from(roll(seed, 33)) - WANDER_RADIUS - 1.0
        };
        flight.wander = Some([
            home[0] + offset(1),
            home[1] + offset(2) / 2.0,
            home[2] + offset(3),
        ]);
    }
    flight.left -= 1;
    let Some(goal) = flight.wander else {
        return;
    };
    let delta = [0, 1, 2].map(|axis| goal[axis] - here[axis]);
    let length = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
    if length < 1.0 {
        flight.left = 0;
        entity.set_velocity(host, [0.0; 3]);
        return;
    }
    entity.set_velocity(host, delta.map(|v| v / length * WANDER_SPEED));
}

fn fire(host: &mut dyn ServerHost, entity: EntityRef, here: [f64; 3], at: [f64; 3], shape: Shape) {
    let Some(level) = entity.level(host) else {
        return;
    };
    let origin = [here[0], here[1] + shape.half_height, here[2]];
    let mut aim = [0, 1, 2].map(|axis| {
        let goal = if axis == 1 {
            at[1] + TARGET_HEIGHT
        } else {
            at[axis]
        };
        goal - origin[axis]
    });
    let length = aim.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-6);
    aim = aim.map(|v| v / length);
    let start = [0, 1, 2].map(|axis| origin[axis] + aim[axis] * shape.lead);
    if let Some(ball) = summon(host, level, start, FIREBALL).and_then(|shot| host.entity(shot)) {
        ball.set_velocity(host, aim.map(|v| v * FIREBALL_SPEED));
    }
}

pub(super) fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    let victim = event.entity as u32;
    let mut flight = flight_get(victim);
    flight.aggro = AGGRO_TICKS;
    flight_put(victim, flight);
}
