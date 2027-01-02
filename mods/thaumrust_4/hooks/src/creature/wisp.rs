use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;
use tc::aspect::ASPECTS;

const RANGE_SQR: f64 = 256.0;
const MELEE_SQR: f64 = 9.0;
const ZAP_PERIOD: u32 = 40;
const ZAP_DAMAGE: f32 = 3.0;
const DEFAULT_COLOUR: u32 = 0xFFFFFF;

static COLOURS: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);
static TICKS: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

fn primals() -> impl Iterator<Item = &'static tc::aspect::Aspect> {
    ASPECTS.iter().filter(|aspect| aspect.parts.is_none())
}

pub fn join(id: u32) {
    let count = primals().count();
    let Some(aspect) = primals().nth(id as usize % count.max(1)) else {
        return;
    };
    if let Ok(mut colours) = COLOURS.lock() {
        colours
            .get_or_insert_with(HashMap::new)
            .insert(id, aspect.colour);
    }
}

pub fn colour(id: u32) -> u32 {
    COLOURS
        .lock()
        .ok()
        .and_then(|colours| colours.as_ref().and_then(|map| map.get(&id).copied()))
        .unwrap_or(DEFAULT_COLOUR)
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let due = {
        let Ok(mut ticks) = TICKS.lock() else {
            return;
        };
        let count = ticks
            .get_or_insert_with(HashMap::new)
            .entry(id)
            .or_insert(0);
        *count = count.wrapping_add(1);
        *count % ZAP_PERIOD == 0
    };
    if !due {
        return;
    }
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let Some(at) = target.position(host) else {
        return;
    };
    if entity
        .distance_to_sqr(host, at)
        .is_some_and(|d| (MELEE_SQR..=RANGE_SQR).contains(&d))
    {
        let _ = target.hurt(host, "minecraft:magic", ZAP_DAMAGE, None, None);
        let _ = entity.play_sound(host, "thaumcraft:wisplive", 0.6, 1.2);
    }
}

pub fn forget() {
    if let Ok(mut colours) = COLOURS.lock() {
        *colours = None;
    }
    if let Ok(mut ticks) = TICKS.lock() {
        *ticks = None;
    }
}
