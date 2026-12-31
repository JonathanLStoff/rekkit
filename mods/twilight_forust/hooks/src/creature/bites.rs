use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

const REACH_SQR: f64 = 4.0;
const HUNGER_TICKS: i32 = 300;
const MOSQUITO_PERIOD: u32 = 20;

static TICKS: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

pub(super) fn clear() {
    if let Ok(mut m) = TICKS.lock() {
        *m = None;
    }
}

pub(super) fn due(id: u32, period: u32) -> bool {
    let Ok(mut ticks) = TICKS.lock() else {
        return false;
    };
    let count = ticks
        .get_or_insert_with(HashMap::new)
        .entry(id)
        .or_insert(0);
    *count = count.wrapping_add(1);
    *count % period == 0
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    if !due(id, MOSQUITO_PERIOD) {
        return;
    }
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let Some(at) = target.position(host) else {
        return;
    };
    if !entity
        .distance_to_sqr(host, at)
        .is_some_and(|d| d <= REACH_SQR)
    {
        return;
    }
    let Some(key) = host.effect_key("minecraft:hunger") else {
        return;
    };
    if let Some(living) = host.living(target) {
        let effect = ActiveEffect::new(key, HUNGER_TICKS, 0, false, true, true);
        living.add_effect(host, &effect);
    }
}
