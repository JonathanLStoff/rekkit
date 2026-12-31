use super::saved;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack as Engine;

const PROJECTILE: &str = "minecraft:small_fireball";
pub(super) const SHOT_ITEM: &str = "minecraft:fire_charge";
const SHOT_MIN: u32 = 20;
const SHOT_SPREAD: u32 = 21;
const RANGE_SQR: f64 = 576.0;
const BURST_SQR: f64 = 4.0;
const SHOT_SPEED: f64 = 1.0;
const BURST_DAMAGE: f32 = 4.662;
const FATIGUE_TICKS: i32 = 160;
const SCREECH_ONE_IN: u32 = 10;
const ESSENCE_UNDEAD: &str = "thaumrust_4:ethereal_essence";
const ESSENCE_ELDRITCH: &str = "thaumrust_4:crystallized_essence";
const FATIGUE: &str = "minecraft:mining_fatigue";
const BLINDNESS: &str = "minecraft:blindness";
const SCREECH_TICKS: i32 = 400;

pub(super) fn aim(host: &mut dyn ServerHost, id: u32) -> Option<[f64; 3]> {
    let mut saved = saved::read(host, id);
    if saved.shot > 0 {
        saved.shot -= 1;
        saved::write(host, id, saved);
        return None;
    }
    saved.shot = SHOT_MIN + id % SHOT_SPREAD;
    saved::write(host, id, saved);
    let entity = host.entity(id)?;
    let mob = host.mob(entity)?;
    let target = mob.target(host)?.entity();
    let at = target.position(host)?;
    entity
        .distance_to_sqr(host, at)
        .is_some_and(|d| d <= RANGE_SQR)
        .then_some(at)
}

pub(super) fn shoot(
    host: &mut dyn ServerHost,
    shooter: u32,
    to: [f64; 3],
    speed: f64,
) -> Option<()> {
    let entity = host.entity(shooter)?;
    let from = entity.position(host)?;
    let kind = Identifier::parse(PROJECTILE).ok()?;
    let game = Game::new(host)?;
    let stack = game.engine(&Engine {
        item: SHOT_ITEM.into(),
        count: 1,
        damage: 0,
        extra: None,
    })?;
    let shot = game.host.spawn_projectile_from_rotation(
        LivingRef::new(entity),
        &kind,
        &stack,
        0.0,
        speed as f32,
        0.0,
    )?;
    let dir = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = dir
        .iter()
        .map(|v| v * v)
        .sum::<f64>()
        .sqrt()
        .max(f64::EPSILON);
    shot.entity()
        .set_velocity(game.host, dir.map(|v| v / len * speed));
    Some(())
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(at) = aim(host, id) else {
        return;
    };
    if saved::roll(host, id, SCREECH_ONE_IN) == Some(0) {
        screech(host, id);
        return;
    }
    let _ = shoot(host, id, at, SHOT_SPEED);
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(victim) = mob.target(host) else {
        return;
    };
    if !entity
        .distance_to_sqr(host, at)
        .is_some_and(|d| d <= BURST_SQR)
    {
        return;
    }
    if let Some(effect) = host.effect_key(FATIGUE) {
        let _ = victim.add_effect(
            host,
            &ActiveEffect::new(effect, FATIGUE_TICKS, 0, false, true, true),
        );
    }
    let _ = victim
        .entity()
        .hurt(host, "minecraft:magic", BURST_DAMAGE, None, None);
}

fn screech(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(victim) = mob.target(host) else {
        return;
    };
    if let Some(effect) = host.effect_key(BLINDNESS) {
        let _ = victim.add_effect(
            host,
            &ActiveEffect::new(effect, SCREECH_TICKS, 0, false, true, true),
        );
    }
}

pub fn drops(host: &mut dyn ServerHost, id: u32, event: &mut LivingDropsEvent<'_>) {
    let Some(at) = host.entity(id).and_then(|entity| entity.position(host)) else {
        return;
    };
    for key in [ESSENCE_UNDEAD, ESSENCE_ELDRITCH] {
        if saved::roll(host, id, 2) != Some(0) {
            continue;
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        if let Some(item) = game.engine(&Engine {
            item: key.into(),
            count: 2,
            damage: 0,
            extra: None,
        }) {
            event
                .drops
                .push(ItemDrop::new(item, at, [0.0, 0.2, 0.0], 10));
        }
    }
}
