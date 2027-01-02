use super::bites::due;
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::Mutex;

const TOME: &str = "twilight_forust:death_tome";
const TOME_BOLT: &str = "twilight_forust:tome_bolt";
const GHAST: &str = "twilight_forust:tower_ghast";
const FIREBALL: &str = "minecraft:large_fireball";
const TOME_PERIOD: u32 = 60;
const TOME_MIN_SQR: f64 = 9.0;
const TOME_RANGE_SQR: f64 = 100.0;
const GHAST_RANGE_SQR: f64 = 100.0;
const TOME_SPEED: f32 = 1.6;
const TOME_DAMAGE: f64 = 6.0;
const FIREBALL_SPEED: f64 = 0.1;
const SHOT_OFFSET: f64 = 0.5;
const AGGRO_TICKS: u32 = 20;
const CHARGE_TICKS: i32 = 20;
const PAUSE_TICKS: i32 = -40;

#[derive(Default, Clone, Copy)]
struct Ghast {
    aggro: u32,
    charge: i32,
    aggressive: bool,
    shots: u32,
}

static GHASTS: Mutex<Option<HashMap<u32, Ghast>>> = Mutex::new(None);

pub(super) fn clear() {
    if let Ok(mut m) = GHASTS.lock() {
        *m = None;
    }
}

pub fn tick(host: &mut dyn ServerHost, id: u32, kind: &str) {
    match kind {
        TOME => tome_tick(host, id),
        GHAST => ghast_tick(host, id),
        _ => {}
    }
}

fn aim(host: &mut dyn ServerHost, id: u32) -> Option<(EntityRef, LevelRef, [f64; 3], [f64; 3])> {
    let entity = host.entity(id)?;
    let mob = host.mob(entity)?;
    let target = mob.target(host).map(LivingRef::entity)?;
    let from = entity.position(host)?;
    let at = target.position(host)?;
    let level = entity.level(host)?;
    Some((entity, level, from, at))
}

fn tome_tick(host: &mut dyn ServerHost, id: u32) {
    if !due(id, TOME_PERIOD) {
        return;
    }
    let Some((entity, level, from, at)) = aim(host, id) else {
        return;
    };
    if !entity
        .distance_to_sqr(host, at)
        .is_some_and(|d| (TOME_MIN_SQR..=TOME_RANGE_SQR).contains(&d))
    {
        return;
    }
    if level.line_of_sight(host, from, at) != Some(true) {
        return;
    }
    let Some(key) = Game::at(host, level).key(TOME_BOLT) else {
        return;
    };
    let Some(stack) = ItemStack::new(key, 1) else {
        return;
    };
    let Ok(kind) = Identifier::parse(TOME_BOLT) else {
        return;
    };
    let Some(owner) = host.living(entity) else {
        return;
    };
    let Some(bolt) =
        host.spawn_projectile_from_rotation(owner, &kind, &stack, 0.0, TOME_SPEED, 0.0)
    else {
        return;
    };
    bolt.set_base_damage(host, TOME_DAMAGE);
}

pub fn impact(host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    if event.entity_kind == TOME {
        return;
    }
    let (Some(target), Some(owner)) = (event.entity, host.entity(event.owner)) else {
        return;
    };
    let Some(kind) = owner.kind(host) else {
        return;
    };
    if kind.id(host) != TOME {
        return;
    }
    let ticks = match owner.level(host).and_then(|level| level.difficulty(host)) {
        Some("peaceful") => 60,
        Some("normal") => 140,
        Some(_) => 180,
        None => return,
    };
    let (Some(key), Some(entity)) = (host.effect_key("minecraft:wither"), host.entity(target))
    else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    living.add_effect(host, &ActiveEffect::new(key, ticks, 1, false, true, true));
}

fn ghast_tick(host: &mut dyn ServerHost, id: u32) {
    let mut ghast = GHASTS
        .lock()
        .ok()
        .and_then(|mut ghasts| ghasts.get_or_insert_with(HashMap::new).get(&id).copied())
        .unwrap_or_default();
    match aim(host, id) {
        Some((entity, level, from, at))
            if entity
                .distance_to_sqr(host, at)
                .is_some_and(|d| d <= GHAST_RANGE_SQR) =>
        {
            if ghast.aggressive {
                ghast.charge += 1;
                if ghast.charge >= CHARGE_TICKS {
                    shoot(host, level, from, at);
                    ghast.charge = PAUSE_TICKS;
                    ghast.shots = ghast.shots.wrapping_add(1);
                    if super::animals::roll(u64::from(id) + u64::from(ghast.shots), 6) == 0 {
                        ghast.aggressive = false;
                    }
                }
            } else {
                ghast.aggro += 1;
                if ghast.aggro >= AGGRO_TICKS {
                    ghast.aggressive = true;
                    ghast.aggro = 0;
                }
                if ghast.charge < 0 {
                    ghast.charge += 1;
                }
            }
        }
        _ => ghast = Ghast::default(),
    }
    if let Ok(mut ghasts) = GHASTS.lock() {
        ghasts.get_or_insert_with(HashMap::new).insert(id, ghast);
    }
}

fn shoot(host: &mut dyn ServerHost, level: LevelRef, from: [f64; 3], at: [f64; 3]) {
    let delta = [0, 1, 2].map(|axis| at[axis] - from[axis]);
    let length = delta.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-6);
    let direction = delta.map(|v| v / length);
    let spawn = [0, 1, 2].map(|axis| from[axis] + direction[axis] * SHOT_OFFSET);
    if let Some(ball) = host
        .summon(level.dimension_id(), FIREBALL, spawn, Compound::default())
        .and_then(|shot| host.entity(shot))
    {
        ball.set_velocity(host, direction.map(|v| v * FIREBALL_SPEED));
    }
}
