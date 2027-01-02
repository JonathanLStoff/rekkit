use super::minotaur::charge_tick;
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::Mutex;

const SPIT_PERIOD: u32 = 30;
const SPIT_MAX_SQR: f64 = 256.0;
const SPIT_SPEED: f32 = 1.2;
const CLOSE_SQR: f64 = 9.0;
const BACK_SPEED: f64 = 0.3;
const BREATH_PERIOD: u32 = 60;
const BREATH_TICKS: u32 = 10;
const BREATH_RANGE_SQR: f64 = 25.0;
const BURN_TICKS: i32 = 60;
const CARRY_PERIOD: u32 = 200;
const GRAB_SQR: f64 = 2.25;

static TICKS: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

pub(super) fn clear() {
    if let Ok(mut m) = TICKS.lock() {
        *m = None;
    }
}

fn phase(id: u32, period: u32) -> u32 {
    let Ok(mut ticks) = TICKS.lock() else {
        return 0;
    };
    let count = ticks
        .get_or_insert_with(HashMap::new)
        .entry(id)
        .or_insert(0);
    *count = (*count + 1) % period;
    *count
}

fn launch(host: &mut dyn ServerHost, id: u32, item: &str, speed: f32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(level) = entity.level(host) else {
        return;
    };
    let Some(key) = Game::at(host, level).key(item) else {
        return;
    };
    let Some(stack) = ItemStack::new(key, 1) else {
        return;
    };
    let Ok(kind) = Identifier::parse(item) else {
        return;
    };
    let Some(owner) = host.living(entity) else {
        return;
    };
    let _ = host.spawn_projectile_from_rotation(owner, &kind, &stack, 0.0, speed, 0.0);
}

pub fn slime_tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let (Some(me), Some(them), Some(level)) = (
        entity.position(host),
        target.position(host),
        entity.level(host),
    ) else {
        return;
    };
    let offset = [me[0] - them[0], 0.0, me[2] - them[2]];
    let dist_sqr = offset[0] * offset[0] + offset[2] * offset[2];
    if dist_sqr < CLOSE_SQR {
        let length = dist_sqr.sqrt().max(1e-6);
        entity.set_velocity(
            host,
            [
                offset[0] / length * BACK_SPEED,
                0.0,
                offset[2] / length * BACK_SPEED,
            ],
        );
    }
    if phase(id, SPIT_PERIOD) != 0 {
        return;
    }
    let in_range = entity
        .distance_to_sqr(host, them)
        .is_some_and(|d| d <= SPIT_MAX_SQR);
    if in_range && level.line_of_sight(host, me, them) == Some(true) {
        launch(host, id, "minecraft:snowball", SPIT_SPEED);
    }
}

pub fn fire_tick(host: &mut dyn ServerHost, id: u32) {
    if phase(id, BREATH_PERIOD) >= BREATH_TICKS {
        return;
    }
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let (Some(me), Some(them), Some(level)) = (
        entity.position(host),
        target.position(host),
        entity.level(host),
    ) else {
        return;
    };
    let in_range = entity
        .distance_to_sqr(host, them)
        .is_some_and(|d| d <= BREATH_RANGE_SQR);
    if in_range && level.line_of_sight(host, me, them) == Some(true) {
        let _ = target.set_remaining_fire_ticks(host, BURN_TICKS);
    }
}

pub fn pinch_tick(host: &mut dyn ServerHost, id: u32) {
    charge_tick(host, id);
    let cycle = phase(id, CARRY_PERIOD);
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    if cycle == 0 {
        if let (Some(me), Some(them)) = (entity.position(host), target.position(host)) {
            let close = (me[0] - them[0]).powi(2) + (me[2] - them[2]).powi(2) <= GRAB_SQR;
            if close {
                let _ = target.start_riding(host, entity, true);
            }
        }
    } else if cycle == CARRY_PERIOD / 2 {
        let _ = target.stop_riding(host);
    }
}
