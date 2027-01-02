use super::saved;
use super::trade;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack as Engine;
use std::collections::HashMap;
use std::sync::Mutex;

const MELEE: u8 = 0;
pub(super) const WAND: u8 = 1;
const BOW: u8 = 2;
const ROLLS: u32 = 20;
const RANGE_SQR: f64 = 225.0;
const MIN_RANGE_SQR: f64 = 9.0;
const SHOT_DAMAGE: f32 = 3.0;
const ARROW: &str = "minecraft:arrow";
const ARROW_SPEED: f64 = 1.6;
const WAND_INTERVAL: u32 = 20;
const WAND_SPREAD: u32 = 11;
const BOW_INTERVAL: u32 = 20;
const BOW_SPREAD: u32 = 31;
const ANGER_MIN: u32 = 400;
const ANGER_SPREAD: u32 = 400;
const SAVE_EVERY: u32 = 20;
const GATHER_EVERY: u32 = 10;
const SPREAD_XZ: f64 = 16.0;
const SPREAD_Y: f64 = 8.0;
const HEAL_EVERY: u32 = 40;
const MAX_HEALTH: f32 = 30.0;
const TAME_ROLL: u32 = 10;

struct Pech {
    kind: u8,
    shot: u32,
    anger: u32,
    scan: u32,
    heal: u32,
    pending: bool,
    pos: [f64; 3],
}

static PECHS: Mutex<Option<HashMap<u32, Pech>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut HashMap<u32, Pech>) -> R) -> Option<R> {
    let mut guard = PECHS.lock().ok()?;
    Some(f(guard.get_or_insert_with(HashMap::new)))
}

fn roll_kind(host: &mut dyn ServerHost, id: u32) -> u8 {
    match saved::roll(host, id, ROLLS) {
        Some(0 | 12) => WAND,
        Some(2 | 4 | 10 | 11 | 13) => BOW,
        _ => MELEE,
    }
}

pub fn join(host: &mut dyn ServerHost, id: u32) {
    let mut saved = saved::read(host, id);
    let kind = match saved.kind {
        Some(kind) => kind,
        None => {
            let kind = roll_kind(host, id);
            saved.kind = Some(kind);
            saved::write(host, id, saved);
            kind
        }
    };
    with(|pechs| {
        pechs.insert(
            id,
            Pech {
                kind,
                shot: 0,
                anger: saved.anger,
                scan: id % GATHER_EVERY,
                heal: 0,
                pending: false,
                pos: [0.0; 3],
            },
        );
    });
}

pub fn hit(id: u32) {
    with(|pechs| {
        if let Some(pech) = pechs.get_mut(&id) {
            pech.anger = ANGER_MIN + id % ANGER_SPREAD;
            pech.pending = true;
        }
    });
}

fn interval(id: u32, kind: u8) -> u32 {
    match kind {
        WAND => WAND_INTERVAL + id % WAND_SPREAD,
        _ => BOW_INTERVAL + id % BOW_SPREAD,
    }
}

fn near(id: u32, at: [f64; 3]) -> Vec<u32> {
    with(|pechs| {
        pechs
            .iter()
            .filter(|(other, pech)| {
                **other != id
                    && (pech.pos[0] - at[0]).abs() <= SPREAD_XZ
                    && (pech.pos[1] - at[1]).abs() <= SPREAD_Y
                    && (pech.pos[2] - at[2]).abs() <= SPREAD_XZ
            })
            .map(|(other, _)| *other)
            .collect()
    })
    .unwrap_or_default()
}

fn gather(host: &mut dyn ServerHost, id: u32, entity: EntityRef, at: [f64; 3]) -> bool {
    let due = with(|pechs| {
        let pech = pechs.get_mut(&id)?;
        pech.scan += 1;
        Some(pech.scan % GATHER_EVERY == 0)
    })
    .flatten()
    .unwrap_or(false);
    if !due || saved::read(host, id).tame {
        return false;
    }
    let Some(level) = entity.level(host) else {
        return false;
    };
    let Some(value) = trade::gather(host, level, at) else {
        return false;
    };
    let tamed = saved::roll(host, id, TAME_ROLL).is_some_and(|n| n < value);
    let mut saved = saved::read(host, id);
    saved.anger = 0;
    saved.tame |= tamed;
    saved::write(host, id, saved);
    with(|pechs| {
        if let Some(pech) = pechs.get_mut(&id) {
            pech.anger = 0;
        }
    });
    true
}

fn regen(host: &mut dyn ServerHost, id: u32, entity: EntityRef) {
    let due = with(|pechs| {
        let pech = pechs.get_mut(&id)?;
        pech.heal += 1;
        Some(pech.heal % HEAL_EVERY == 0)
    })
    .flatten()
    .unwrap_or(false);
    if !due {
        return;
    }
    let Some(living) = host.living(entity) else {
        return;
    };
    let Some(health) = living.health(&*host) else {
        return;
    };
    if health < MAX_HEALTH {
        living.set_health(&mut *host, (health + 1.0).min(MAX_HEALTH));
    }
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    regen(host, id, entity);
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(at) = entity.position(host) else {
        return;
    };
    let Some((kind, anger, write)) = with(|pechs| {
        let pech = pechs.get_mut(&id)?;
        pech.pos = at;
        let before = pech.anger;
        pech.anger = pech.anger.saturating_sub(1);
        let write =
            std::mem::take(&mut pech.pending) || (before > 0 && pech.anger % SAVE_EVERY == 0);
        Some((pech.kind, pech.anger, write))
    })
    .flatten() else {
        return;
    };
    if write {
        let mut saved = saved::read(host, id);
        saved.anger = anger;
        if anger > 0 {
            saved.tame = false;
        }
        saved::write(host, id, saved);
    }
    if gather(host, id, entity, at) || anger == 0 {
        return;
    }
    let Some(victim) = mob.target(host) else {
        return;
    };
    for other in near(id, at) {
        let Some(other_entity) = host.entity(other) else {
            continue;
        };
        if let Some(other_mob) = host.mob(other_entity) {
            other_mob.set_target(host, Some(victim));
        }
        with(|pechs| {
            if let Some(pech) = pechs.get_mut(&other) {
                pech.anger = pech.anger.max(ANGER_MIN);
                pech.pending = true;
            }
        });
    }
    if kind == MELEE {
        return;
    }
    let due = with(|pechs| {
        let pech = pechs.get_mut(&id)?;
        pech.shot += 1;
        (pech.shot >= interval(id, kind)).then(|| pech.shot = 0)
    })
    .flatten()
    .is_some();
    if !due {
        return;
    }
    let target = victim.entity();
    let Some(to) = target.position(host) else {
        return;
    };
    let Some(dist) = entity.distance_to_sqr(host, to) else {
        return;
    };
    if !(MIN_RANGE_SQR..=RANGE_SQR).contains(&dist) {
        return;
    }
    let Some(living) = host.living(entity) else {
        return;
    };
    if living.has_line_of_sight(host, target) != Some(true) {
        return;
    }
    if kind == WAND {
        let _ = target.hurt(host, "minecraft:magic", SHOT_DAMAGE, None, None);
        return;
    }
    shoot(host, entity, at, to);
}

fn shoot(host: &mut dyn ServerHost, shooter: EntityRef, from: [f64; 3], to: [f64; 3]) {
    let Ok(kind) = Identifier::parse(ARROW) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let Some(stack) = game.engine(&Engine {
        item: ARROW.into(),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return;
    };
    let Some(arrow) = game.host.spawn_projectile_from_rotation(
        LivingRef::new(shooter),
        &kind,
        &stack,
        0.0,
        ARROW_SPEED as f32,
        0.0,
    ) else {
        return;
    };
    let dir = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
        .sqrt()
        .max(f64::EPSILON);
    let velocity = dir.map(|v| v / len * ARROW_SPEED);
    arrow.entity().set_velocity(game.host, velocity);
}

pub fn interact(
    host: &mut dyn ServerHost,
    id: u32,
    player: u128,
    stack: &ItemStack,
) -> Option<InteractionResult> {
    let kind = saved::read(host, id).kind.unwrap_or(MELEE);
    trade::interact(host, id, kind, player, stack)
}

pub fn forget() {
    let _ = with(|pechs| pechs.clear());
}
