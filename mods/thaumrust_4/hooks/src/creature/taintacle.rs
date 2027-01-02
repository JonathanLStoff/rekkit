use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

const REACH_SQR: f64 = 36.0;
const RISE: f64 = -0.5;
const HEIGHT: f64 = 3.0;
const COOLDOWN: u32 = 20;
const DAMAGE: f32 = 7.0;

static COOLDOWNS: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

fn ready(id: u32) -> bool {
    let Ok(mut map) = COOLDOWNS.lock() else {
        return false;
    };
    let timer = map.get_or_insert_with(HashMap::new).entry(id).or_insert(0);
    if *timer > 0 {
        *timer -= 1;
        return false;
    }
    *timer = COOLDOWN;
    true
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    entity.set_velocity(host, [0.0; 3]);
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(victim) = mob.target(host) else {
        return;
    };
    let target = victim.entity();
    let (Some(at), Some(to)) = (entity.position(host), target.position(host)) else {
        return;
    };
    let dx = to[0] - at[0];
    let dz = to[2] - at[2];
    let dy = to[1] - at[1];
    if !(RISE..=HEIGHT).contains(&dy) || dx * dx + dz * dz > REACH_SQR {
        return;
    }
    if ready(id) {
        let _ = target.hurt(host, "minecraft:magic", DAMAGE, None, None);
    }
}

pub fn forget() {
    if let Ok(mut map) = COOLDOWNS.lock() {
        *map = None;
    }
}
