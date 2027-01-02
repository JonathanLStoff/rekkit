use mod_api::*;
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

const LIFT: f64 = 0.4;
const AIRBORNE_DAMAGE: f32 = 4.0;

type Set = Mutex<Option<HashSet<u32>>>;

static GOLEMS: Set = Mutex::new(None);
static AIRBORNE: Set = Mutex::new(None);
static LIFTS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static ROLLS: AtomicU32 = AtomicU32::new(0);

pub(super) fn clear() {
    for set in [&GOLEMS, &AIRBORNE] {
        if let Ok(mut s) = set.lock() {
            *s = None;
        }
    }
    if let Ok(mut lifts) = LIFTS.lock() {
        lifts.clear();
    }
}

fn insert(set: &Set, id: u32) {
    if let Ok(mut guard) = set.lock() {
        guard.get_or_insert_with(HashSet::new).insert(id);
    }
}

fn remove(set: &Set, id: u32) {
    if let Ok(mut guard) = set.lock() {
        guard.as_mut().map(|set| set.remove(&id));
    }
}

fn contains(set: &Set, id: u32) -> bool {
    set.lock()
        .ok()
        .is_some_and(|guard| guard.as_ref().is_some_and(|set| set.contains(&id)))
}

pub(super) fn golem_tick(id: u32) {
    insert(&GOLEMS, id);
}

pub(super) fn broodling_tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    if entity.on_ground(host).unwrap_or(true) {
        remove(&AIRBORNE, id);
    } else {
        insert(&AIRBORNE, id);
    }
}

pub(super) fn lift_tick(host: &mut dyn ServerHost, id: u32) {
    let Ok(mut lifts) = LIFTS.lock() else {
        return;
    };
    if !lifts.contains(&id) {
        return;
    }
    lifts.retain(|&pending| pending != id);
    drop(lifts);
    if let Some(entity) = host.entity(id) {
        entity.set_velocity(host, [0.0, LIFT, 0.0]);
    }
}

pub(super) fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    let causing = event.source.causing as u32;
    if causing == 0 || event.container.new_damage() <= 0.0 {
        return;
    }
    if contains(&GOLEMS, causing)
        && let Ok(mut lifts) = LIFTS.lock()
    {
        lifts.push(event.entity as u32);
    }
    if contains(&AIRBORNE, causing)
        && super::animals::roll(
            u64::from(ROLLS.fetch_add(1, Ordering::Relaxed)) ^ u64::from(causing),
            2,
        ) == 0
    {
        event.container.set_new_damage(AIRBORNE_DAMAGE);
    }
}
