use super::boss::{self, Boss};
use super::{guardian, saved};
use mod_api::*;

const SPAWN_TICKS: u32 = 150;
const MAX_HEALTH: f32 = 200.0;
const SHIELD_START: f32 = MAX_HEALTH * 0.66;
const SHIELD_EVERY: u32 = 25;
const FRENZY_TICKS: u32 = 150;
const ORB_SPEED: f64 = 1.0;
const SONIC_ONE_IN: u32 = 5;
const SONIC_KNOCK: f64 = 1.5;
const SONIC_UP: f64 = 0.1;
const SONIC_RANGE_SQR: f64 = 1024.0;
const SONIC_TICKS: i32 = 400;
const BLINDNESS: &str = "minecraft:blindness";
const TITLES: usize = 15;
const ATTACK_BASE: f64 = 10.0;
const RING_START: u32 = 120;
const RING_EVERY: u32 = 10;
const RING_COLOUR: [f32; 3] = [0.5, 0.0, 1.0];

pub(super) fn joined(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let mut boss = boss::set_title(host, id, TITLES);
    boss.timer = SPAWN_TICKS;
    boss.shield = SHIELD_START;
    boss.home = entity.position(host);
    let health = host
        .living(entity)
        .and_then(|living| living.health(&*host))
        .unwrap_or(MAX_HEALTH);
    boss::store(host, id, boss, health);
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let mut boss = boss::load(host, id);
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(health) = boss::common(host, id, &mut boss, ATTACK_BASE) else {
        return;
    };
    entity.set_velocity(host, [0.0; 3]);
    if boss.timer > 0 {
        boss.timer -= 1;
    } else if boss.frenzy > 0 {
        frenzy(host, &mut boss, entity);
    } else {
        boss.pulse += 1;
        if boss.shield < SHIELD_START && boss.pulse.is_multiple_of(SHIELD_EVERY) {
            boss.shield = (boss.shield + 1.0).min(SHIELD_START);
        }
        if let Some(at) = guardian::aim(host, id) {
            if saved::roll(host, id, SONIC_ONE_IN) == Some(0) {
                sonic(host, entity, at);
            } else {
                let _ = guardian::shoot(host, id, at, ORB_SPEED);
            }
        }
    }
    boss::store(host, id, boss, health);
}

fn frenzy(host: &mut dyn ServerHost, boss: &mut Boss, entity: EntityRef) {
    if let Some(home) = boss.home.filter(|_| boss.frenzy == FRENZY_TICKS) {
        entity.teleport_to(host, home, None);
    }
    if boss.frenzy <= RING_START
        && boss.frenzy >= RING_EVERY
        && boss.frenzy.is_multiple_of(RING_EVERY)
    {
        ring(host, entity, boss.frenzy);
    }
    boss.frenzy -= 1;
    if boss.frenzy == 0 {
        boss.shield = SHIELD_START;
    }
}

fn ring(host: &mut dyn ServerHost, entity: EntityRef, counter: u32) {
    let Some(centre) = entity.position(host) else {
        return;
    };
    let radius = f64::from(FRENZY_TICKS - counter) / 8.0;
    let step = 2.0 * (1.0 + f64::from(counter) / 8.0);
    let mut angle: f64 = 0.0;
    while angle < 360.0 {
        let rad = angle.to_radians();
        let at = [
            centre[0] + radius * rad.cos(),
            centre[1] + 1.0,
            centre[2] + radius * rad.sin(),
        ];
        boss::dust(host, entity, at, RING_COLOUR);
        angle += step;
    }
}

fn sonic(host: &mut dyn ServerHost, entity: EntityRef, at: [f64; 3]) {
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(victim) = mob.target(host) else {
        return;
    };
    let Some(from) = entity.position(host) else {
        return;
    };
    if !entity
        .distance_to_sqr(host, at)
        .is_some_and(|d| d <= SONIC_RANGE_SQR)
    {
        return;
    }
    let dir = [at[0] - from[0], 0.0, at[2] - from[2]];
    let len = (dir[0] * dir[0] + dir[2] * dir[2]).sqrt().max(f64::EPSILON);
    let push = [
        dir[0] / len * SONIC_KNOCK,
        SONIC_UP,
        dir[2] / len * SONIC_KNOCK,
    ];
    victim.entity().set_velocity(host, push);
    if let Some(effect) = host.effect_key(BLINDNESS) {
        let _ = victim.add_effect(
            host,
            &ActiveEffect::new(effect, SONIC_TICKS, 0, false, true, true),
        );
    }
}
