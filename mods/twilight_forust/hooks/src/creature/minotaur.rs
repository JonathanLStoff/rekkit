use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

const CHARGE_MIN_SQR: f64 = 16.0;
const CHARGE_MAX_SQR: f64 = 256.0;
const WINDUP: u32 = 15;
const WINDUP_SPREAD: u32 = 30;
const RUSH: u32 = 20;
const RUSH_SPEED: f64 = 0.55;
const HIT_SQR: f64 = 2.25;
const HIT_DAMAGE: f32 = 7.0;
const LIFT: f64 = 0.4;

#[derive(Clone, Copy)]
enum Charge {
    Idle,
    Windup(u32),
    Rush([f64; 3], u32),
}

static STATES: Mutex<Option<HashMap<u32, Charge>>> = Mutex::new(None);

pub(super) fn clear() {
    if let Ok(mut states) = STATES.lock() {
        *states = None;
    }
}

fn get(id: u32) -> Charge {
    STATES
        .lock()
        .ok()
        .and_then(|mut states| states.get_or_insert_with(HashMap::new).get(&id).copied())
        .unwrap_or(Charge::Idle)
}

fn set(id: u32, state: Charge) {
    if let Ok(mut states) = STATES.lock() {
        states.get_or_insert_with(HashMap::new).insert(id, state);
    }
}

pub(crate) fn forget(id: u32) {
    if let Ok(mut states) = STATES.lock() {
        states.get_or_insert_with(HashMap::new).remove(&id);
    }
}

fn sees(host: &mut dyn ServerHost, entity: EntityRef, target: EntityRef) -> bool {
    host.living(entity)
        .and_then(|living| living.has_line_of_sight(host, target))
        .unwrap_or(false)
}

pub(crate) fn charge_tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        set(id, Charge::Idle);
        return;
    };
    let (Some(me), Some(them)) = (entity.position(host), target.position(host)) else {
        return;
    };
    let offset = [them[0] - me[0], 0.0, them[2] - me[2]];
    let dist_sqr = offset[0] * offset[0] + offset[2] * offset[2];
    match get(id) {
        Charge::Idle => {
            if (CHARGE_MIN_SQR..=CHARGE_MAX_SQR).contains(&dist_sqr)
                && entity.on_ground(host).unwrap_or(false)
                && sees(host, entity, target)
            {
                set(id, Charge::Windup(WINDUP + id % WINDUP_SPREAD));
            }
        }
        Charge::Windup(left) => {
            entity.set_velocity(host, [0.0; 3]);
            let next = if left > 1 {
                Charge::Windup(left - 1)
            } else {
                let length = dist_sqr.sqrt().max(1e-6);
                Charge::Rush(offset.map(|v| v / length * RUSH_SPEED), RUSH)
            };
            set(id, next);
        }
        Charge::Rush(direction, left) => {
            if dist_sqr <= HIT_SQR {
                let _ = target.hurt(
                    host,
                    "minecraft:mob_attack",
                    HIT_DAMAGE,
                    Some(entity),
                    Some(entity),
                );
                target.set_velocity(host, [0.0, LIFT, 0.0]);
                set(id, Charge::Idle);
            } else if left == 0 {
                set(id, Charge::Idle);
            } else {
                entity.set_velocity(host, direction);
                set(id, Charge::Rush(direction, left - 1));
            }
        }
    }
}
