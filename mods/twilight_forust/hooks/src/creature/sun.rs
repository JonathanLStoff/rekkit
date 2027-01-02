use mod_api::*;
use std::collections::BTreeSet;
use std::sync::Mutex;

const DAY: i64 = 24_000;
const DAY_HALF: i64 = 12_000;
const NO_SUN_BURN: &[&str] = &[
    "tower_golem",
    "redcap",
    "redcap_sapper",
    "kobold",
    "boggard",
    "wraith",
];
static BURNING: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());
static OTHER_FIRE: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

pub(super) fn clear() {
    if let Ok(mut s) = BURNING.lock() {
        s.clear();
    }
    if let Ok(mut s) = OTHER_FIRE.lock() {
        s.clear();
    }
}

pub(super) fn other_fire(id: u32) {
    OTHER_FIRE
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .insert(id);
}

pub(super) fn forget(id: u32) {
    BURNING
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .remove(&id);
    OTHER_FIRE
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .remove(&id);
}

pub(super) fn cancel(host: &mut dyn ServerHost, id: u32, name: &str) {
    if !NO_SUN_BURN.contains(&name) {
        forget(id);
        return;
    }
    let Some(entity) = host.entity(id) else {
        forget(id);
        return;
    };
    let burning = entity.is_on_fire(&*host).unwrap_or(false);
    let was_burning = {
        let mut set = BURNING.lock().unwrap_or_else(|poison| poison.into_inner());
        let was = set.contains(&id);
        if burning {
            set.retain(|other| host.entity(*other).is_some());
            set.insert(id);
        } else {
            set.remove(&id);
        }
        was
    };
    let other = {
        let mut set = OTHER_FIRE
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if !burning {
            set.remove(&id);
        }
        set.contains(&id)
    };
    if !burning || was_burning || other || entity.is_in_lava(&*host).unwrap_or(true) {
        return;
    }
    let Some(at) = entity.position(&*host) else {
        return;
    };
    let Some(level) = entity.level(&*host) else {
        return;
    };
    let pos = [
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    ];
    let daylight = level
        .day_time(&*host)
        .is_some_and(|time| time % DAY < DAY_HALF);
    if daylight && level.can_see_sky(&*host, pos).unwrap_or(false) {
        let _ = entity.set_remaining_fire_ticks(host, 0);
    }
}
