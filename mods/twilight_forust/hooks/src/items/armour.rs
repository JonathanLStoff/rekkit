use mod_api::*;
use std::sync::Mutex;

const PIECES: [&str; 4] = [
    "twilight_forust:fiery_helm",
    "twilight_forust:fiery_plate",
    "twilight_forust:fiery_legs",
    "twilight_forust:fiery_boots",
];
const SLOTS: [EquipmentSlot; 4] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];
const REACT_LEVEL: i32 = 2;
const CHANCE_BOUND: i32 = 25;

static PENDING: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());

pub(super) fn clear() {
    if let Ok(mut pending) = PENDING.lock() {
        pending.clear();
    }
}

pub fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    let causing = event.source.causing;
    if causing == 0 || event.container.new_damage() <= 0.0 {
        return;
    }
    if let Ok(mut pending) = PENDING.lock() {
        pending.push((event.entity as u32, causing as u32));
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let hits = match PENDING.lock() {
        Ok(mut pending) => std::mem::take(&mut *pending),
        Err(_) => return,
    };
    for (victim, attacker) in hits {
        let Some(entity) = host.entity(victim) else {
            continue;
        };
        let Some(living) = host.living(entity) else {
            continue;
        };
        let total: i32 = SLOTS
            .iter()
            .filter_map(|slot| living.equipment(&*host, *slot))
            .filter(|worn| PIECES.contains(&worn.item().id(&*host).as_str()))
            .map(|_| REACT_LEVEL)
            .sum();
        if total == 0 {
            continue;
        }
        let Some(level) = entity.level(&*host) else {
            continue;
        };
        let roll = level
            .with_random(&mut *host, |random| random.next_int_bound(CHANCE_BOUND))
            .and_then(Result::ok)
            .unwrap_or(CHANCE_BOUND);
        if roll >= total {
            continue;
        }
        if let Some(target) = host.entity(attacker) {
            target.set_remaining_fire_ticks(host, (total / 2) * 20);
        }
    }
}
