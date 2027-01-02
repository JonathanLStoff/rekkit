use super::bites::due;
use mod_api::*;
use rekkit_hooks::Game;

const BOLT_PERIOD: u32 = 60;
const BOLT_MIN_SQR: f64 = 9.0;
const BOLT_RANGE_SQR: f64 = 100.0;
const BOLT_SPEED: f32 = 1.6;
const WRAITH_SPEED: f64 = 0.15;
const NATURE_DAMAGE: f64 = 2.0;
const BOLT: &str = "twilight_forust:nature_bolt";

pub fn druid_tick(host: &mut dyn ServerHost, id: u32) {
    if !due(id, BOLT_PERIOD) {
        return;
    }
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let (Some(from), Some(at), Some(level)) = (
        entity.position(host),
        target.position(host),
        entity.level(host),
    ) else {
        return;
    };
    if !entity
        .distance_to_sqr(host, at)
        .is_some_and(|d| (BOLT_MIN_SQR..=BOLT_RANGE_SQR).contains(&d))
    {
        return;
    }
    if level.line_of_sight(host, from, at) != Some(true) {
        return;
    }
    let Some(key) = Game::at(host, level).key(BOLT) else {
        return;
    };
    let Some(stack) = ItemStack::new(key, 1) else {
        return;
    };
    let Ok(kind) = Identifier::parse(BOLT) else {
        return;
    };
    let Some(owner) = host.living(entity) else {
        return;
    };
    let Some(bolt) =
        host.spawn_projectile_from_rotation(owner, &kind, &stack, 0.0, BOLT_SPEED, 0.0)
    else {
        return;
    };
    bolt.set_base_damage(host, NATURE_DAMAGE);
}

pub fn wraith_tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let (Some(from), Some(to)) = (entity.position(host), target.position(host)) else {
        return;
    };
    let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let length = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
    if length < 1.0 {
        return;
    }
    entity.set_no_gravity(host, true);
    let step = WRAITH_SPEED / length;
    entity.set_velocity(host, delta.map(|v| v * step));
}

const DRUID: &str = "twilight_forust:skeleton_druid";
const TOME: &str = "twilight_forust:death_tome";

pub fn poison(host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    if event.entity_kind == DRUID {
        return;
    }
    let (Some(target), Some(owner)) = (event.entity, host.entity(event.owner)) else {
        return;
    };
    let Some(kind) = owner.kind(host) else {
        return;
    };
    let tome = kind.id(host) == TOME;
    if !tome && kind.id(host) != DRUID {
        return;
    }
    let (effect, amplifier, ticks) = match (
        tome,
        owner.level(host).and_then(|level| level.difficulty(host)),
    ) {
        (false, Some("easy" | "hard")) => ("minecraft:poison", 0, 140),
        (false, Some("normal")) => ("minecraft:poison", 0, 60),
        (true, Some("peaceful")) => ("minecraft:wither", 1, 60),
        (true, Some("normal")) => ("minecraft:wither", 1, 140),
        (true, Some("easy" | "hard")) => ("minecraft:wither", 1, 180),
        _ => return,
    };
    let (Some(key), Some(entity)) = (host.effect_key(effect), host.entity(target)) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    living.add_effect(
        host,
        &ActiveEffect::new(key, ticks, amplifier, false, true, true),
    );
}
