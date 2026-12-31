use super::saved;
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

const TOUCH_SQR: f64 = 9.0;
const COOLDOWN_MIN: u32 = 10;
const COOLDOWN_SPREAD: u32 = 5;
const WEAKNESS: &str = "minecraft:weakness";
const WEAKNESS_TICKS: i32 = 100;
const LIFE_SPAN: u32 = 200;
const SAVE_EVERY: u32 = 20;

struct Swarm {
    age: u32,
    cooldown: u32,
    summoned: bool,
}

static SWARMS: Mutex<Option<HashMap<u32, Swarm>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut HashMap<u32, Swarm>) -> R) -> Option<R> {
    let mut guard = SWARMS.lock().ok()?;
    Some(f(guard.get_or_insert_with(HashMap::new)))
}

pub fn join(host: &mut dyn ServerHost, id: u32, summoned: bool) {
    let mut saved = saved::read(host, id);
    saved.summoned |= summoned;
    saved::write(host, id, saved);
    with(|swarms| {
        swarms.insert(
            id,
            Swarm {
                age: saved.age,
                cooldown: 0,
                summoned: saved.summoned,
            },
        );
    });
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some((expired, cooldown, age)) = with(|swarms| {
        let swarm = swarms.get_mut(&id)?;
        swarm.age += 1;
        swarm.cooldown = swarm.cooldown.saturating_sub(1);
        Some((
            swarm.summoned && swarm.age > LIFE_SPAN,
            swarm.cooldown,
            swarm.age,
        ))
    })
    .flatten() else {
        return;
    };
    if expired {
        entity.discard(host);
        with(|swarms| swarms.remove(&id));
        return;
    }
    if age % SAVE_EVERY == 0 {
        let mut saved = saved::read(host, id);
        saved.age = age;
        saved::write(host, id, saved);
    }
    if cooldown > 0 {
        return;
    }
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(victim) = mob.target(host) else {
        return;
    };
    let (Some(me), Some(at)) = (entity.position(host), victim.entity().position(host)) else {
        return;
    };
    let horizontal = (me[0] - at[0]).powi(2) + (me[2] - at[2]).powi(2);
    if horizontal > TOUCH_SQR {
        return;
    }
    let cooldown = COOLDOWN_MIN + id % COOLDOWN_SPREAD;
    with(|swarms| {
        if let Some(swarm) = swarms.get_mut(&id) {
            swarm.cooldown = cooldown;
        }
    });
    let Some(effect) = host.effect_key(WEAKNESS) else {
        return;
    };
    let _ = victim.add_effect(
        host,
        &ActiveEffect::new(effect, WEAKNESS_TICKS, 0, false, true, true),
    );
}

pub fn forget() {
    let _ = with(|swarms| swarms.clear());
}
