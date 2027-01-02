use super::saved::{self, Saved};
use super::{PREFIX, THAUMIC_SLIME};
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

const MAX_HEALTH: &str = "minecraft:max_health";
const ATTACK: &str = "minecraft:attack_damage";
const START_SIZE: u32 = 2;
const MAX_SIZE: u32 = 100;
const GROW_CAP: u32 = 10;
const GROW_PERIOD: u32 = 1200;
const MERGE_AGE: u32 = 100;
const MERGE_RANGE_SQR: f64 = 256.0;
const SPIT_MIN_SIZE: u32 = 3;
const SPIT_PERIOD: u32 = 101;
const SPIT_NEAR_SQR: f64 = 16.0;
const SPIT_RANGE_SQR: f64 = 256.0;
const SPIT_SPEED: f64 = 1.5;
const DROP_MAX_SIZE: u32 = 2;
const DROP_ONE_IN: u32 = 3;
const SPLIT_STEP: f64 = 0.5;
const SAVE_EVERY: u32 = 20;

struct Slime {
    size: u32,
    age: u32,
    dim: String,
    pos: [f64; 3],
}

static SLIMES: Mutex<Option<HashMap<u32, Slime>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut HashMap<u32, Slime>) -> R) -> Option<R> {
    let mut guard = SLIMES.lock().ok()?;
    Some(f(guard.get_or_insert_with(HashMap::new)))
}

pub fn join(host: &mut dyn ServerHost, id: u32) {
    let saved = saved::read(host, id);
    let size = saved.size.unwrap_or(START_SIZE);
    if saved.size.is_none() {
        saved::write(
            host,
            id,
            Saved {
                size: Some(size),
                ..saved
            },
        );
    }
    with(|slimes| {
        slimes.entry(id).or_insert(Slime {
            size,
            age: saved.age,
            dim: String::new(),
            pos: [0.0; 3],
        });
    });
}

fn register(host: &mut dyn ServerHost, id: u32, size: u32, dim: String, pos: [f64; 3]) {
    store(host, id, size, 0);
    with(|slimes| {
        slimes.insert(
            id,
            Slime {
                size,
                age: 0,
                dim,
                pos,
            },
        );
    });
}

fn store(host: &mut dyn ServerHost, id: u32, size: u32, age: u32) {
    let mut saved = saved::read(host, id);
    saved.size = Some(size);
    saved.age = age;
    saved::write(host, id, saved);
}

fn size_of(id: u32) -> Option<u32> {
    with(|slimes| slimes.get(&id).map(|slime| slime.size)).flatten()
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    let Some(level) = entity.level(host) else {
        return;
    };
    let dim = level.dimension_id().to_owned();
    let Some(at) = entity.position(host) else {
        return;
    };
    let Some((size, age, grew)) = with(|slimes| {
        let slime = slimes.get_mut(&id)?;
        slime.age += 1;
        slime.dim = dim.clone();
        slime.pos = at;
        let grew = slime.age % GROW_PERIOD == 0 && slime.size < GROW_CAP;
        if grew {
            slime.size += 1;
        }
        Some((slime.size, slime.age, grew))
    })
    .flatten() else {
        return;
    };
    if grew || age % SAVE_EVERY == 0 {
        store(host, id, size, age);
    }
    living.set_attribute_base(host, MAX_HEALTH, f64::from(size));
    living.set_attribute_base(host, ATTACK, f64::from(size));

    if age >= MERGE_AGE && size < MAX_SIZE && merge(host, id, size, at) {
        return;
    }

    if size < SPIT_MIN_SIZE || age % SPIT_PERIOD != 0 {
        return;
    }
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let Some(to) = target.position(host) else {
        return;
    };
    let Some(dist) = entity.distance_to_sqr(host, to) else {
        return;
    };
    if !(SPIT_NEAR_SQR..=SPIT_RANGE_SQR).contains(&dist) {
        return;
    }
    let dir = [to[0] - at[0], to[1] - at[1], to[2] - at[2]];
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
        .sqrt()
        .max(f64::EPSILON);
    let velocity = dir.map(|v| v / len * SPIT_SPEED);
    let Some(child) = host.summon(
        &dim,
        &format!("{PREFIX}{THAUMIC_SLIME}"),
        at,
        Compound::default(),
    ) else {
        return;
    };
    register(host, child, 1, dim.clone(), at);
    if let Some(spit) = host.entity(child) {
        spit.set_velocity(host, velocity);
    }
}

fn merge(host: &mut dyn ServerHost, id: u32, size: u32, at: [f64; 3]) -> bool {
    let Some(target) = with(|slimes| {
        slimes
            .iter()
            .filter(|(other, slime)| {
                **other != id && slime.age > MERGE_AGE && slime.size < MAX_SIZE
            })
            .filter_map(|(other, slime)| {
                let d: f64 = (0..3).map(|i| (slime.pos[i] - at[i]).powi(2)).sum();
                (d <= MERGE_RANGE_SQR).then_some((*other, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(other, _)| other)
    })
    .flatten() else {
        return false;
    };
    let grown = with(|slimes| {
        let other = slimes.get_mut(&target)?;
        other.size = (other.size + size).min(MAX_SIZE);
        Some((other.size, other.age))
    })
    .flatten();
    let Some((grown_size, grown_age)) = grown else {
        return false;
    };
    store(host, target, grown_size, grown_age);
    if let Some(entity) = host.entity(id) {
        entity.discard(host);
    }
    with(|slimes| slimes.remove(&id));
    true
}

pub fn split(host: &mut dyn ServerHost, id: u32) {
    let Some(slime) = with(|slimes| slimes.remove(&id)).flatten() else {
        return;
    };
    let root = (f64::from(slime.size)).sqrt() as u32;
    if root <= 1 {
        return;
    }
    let child_size = slime.size - 1;
    for i in 0..root {
        let offset = f64::from(i) * SPLIT_STEP;
        let at = [slime.pos[0] + offset, slime.pos[1], slime.pos[2] + offset];
        if let Some(child) = host.summon(
            &slime.dim,
            &format!("{PREFIX}{THAUMIC_SLIME}"),
            at,
            Compound::default(),
        ) {
            register(host, child, child_size, slime.dim.clone(), at);
        }
    }
}

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(size) = size_of(event.entity) else {
        return;
    };
    if size > DROP_MAX_SIZE || saved::roll(host, event.entity, DROP_ONE_IN) != Some(0) {
        event.drops.clear();
    }
}

pub fn forget() {
    let _ = with(|slimes| slimes.clear());
}
