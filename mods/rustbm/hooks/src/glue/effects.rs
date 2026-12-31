<<<<<<< HEAD
=======
use rustbm::blasts::contagious::CONTAGIOUS;
use rustbm::effects::{self, Potion};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::{
    ActiveEffect, Compound, EffectKey, EntityRef, EntityTickPreEvent, LivingRef, Registrar,
    ServerHost, Tag,
};
use rekkit_hooks::Game;
use rustbm::blasts::contagious::CONTAGIOUS;
use rustbm::effects::{self, Potion};
use std::sync::OnceLock;

use super::protection;

const MAGIC: &str = "minecraft:magic";
const ICE: &str = "minecraft:ice";
const ZOMBIE_KINDS: [&str; 2] = ["minecraft:zombie", "minecraft:zombified_piglin"];

#[derive(Clone, Copy)]
struct Keys {
    toxin: EffectKey,
    virus: EffectKey,
    frost: EffectKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let keys = Keys {
        toxin: r.effect_key("rustbm:toxin"),
        virus: r.effect_key("rustbm:virus"),
        frost: r.effect_key("rustbm:frost_bite"),
    };
    if KEYS.set(keys).is_err() {
        log::warn!("rustbm: effect keys registered twice");
    }
}

pub fn entity_tick_pre(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    let Some(keys) = KEYS.get().copied() else {
        return;
    };
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    let Some(effects) = living.effects(&*host) else {
        return;
    };
    for effect in effects {
        let Some(potion) = potion(&keys, effect.id) else {
            continue;
        };
        if !potion.acts_at(effect.duration) {
            continue;
        }
        match potion {
            Potion::Toxin => {
                let damage = effects::poison_damage(is_mutant(host, entity));
                hurt(host, entity, damage);
            }
            Potion::Virus => {
                let damage = effects::poison_damage(is_mutant(host, entity));
                hurt(host, entity, damage);
                let protected = entity.position(&*host).is_some_and(|at| {
                    let at = at.map(|c| c.floor() as i32);
                    protection::banned_spread(&*host, event.dimension, at)
                });
                if effects::spreads(protected) {
                    spread(host, entity, effect.amplifier, event.dimension);
                }
            }
            Potion::FrostBite => frost_bite(host, entity, living, &keys, effect.amplifier),
        }
    }
}

fn potion(keys: &Keys, key: EffectKey) -> Option<Potion> {
    [
        (keys.toxin, Potion::Toxin),
        (keys.virus, Potion::Virus),
        (keys.frost, Potion::FrostBite),
    ]
    .into_iter()
    .find(|(k, _)| *k == key)
    .map(|(_, potion)| potion)
}

fn hurt(host: &mut dyn ServerHost, entity: EntityRef, amount: f32) {
    if amount > 0.0 {
        entity.hurt(host, MAGIC, amount, None, None);
    }
}

fn is_mutant(host: &dyn ServerHost, entity: EntityRef) -> bool {
    entity.kind(host).is_some_and(|kind| {
        let id = kind.id(host);
        ZOMBIE_KINDS.contains(&id.as_str())
    })
}

fn frost_bite(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    living: LivingRef,
    keys: &Keys,
    amplifier: i32,
) {
    if let Some(player) = living.player(&*host) {
        player.add_exhaustion(host, effects::frost_exhaustion(amplifier));
    }

    if entity.fire_ticks(&*host).is_some_and(|ticks| ticks > 0) {
        entity.extinguish_fire(host);
        living.remove_effect(host, keys.frost);
    }
    if on_frost(host, entity) {
        hurt(host, entity, effects::FROST_BLOCK_DAMAGE);
    }
    if living.health(&*host).is_some_and(effects::frost_kills) {
        entity.hurt(host, MAGIC, effects::KILL_DAMAGE, None, None);
    }
}

fn on_frost(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let (Some(level), Some([x, y, z])) = (entity.level(&*host), entity.position(&*host)) else {
        return false;
    };
    let below = [x.floor() as i32, y.floor() as i32 - 1, z.floor() as i32];
    Game::at(host, level).native_block(below) == ICE
}

fn spread(host: &mut dyn ServerHost, infected: EntityRef, amplifier: i32, dimension: &str) {
    let (Some(level), Some(center)) = (infected.level(&*host), infected.position(&*host)) else {
        return;
    };
    let (min, max) = effects::spread_box(center);
    let Some(found) = level.entities_in(&*host, min, max) else {
        return;
    };
    let mut nearest: Option<(f64, EntityRef)> = None;
    for entity in found {
        if entity == infected || host.living(entity).is_none() {
            continue;
        }
        let Some(pos) = entity.position(&*host) else {
            continue;
        };
        let d = distance_squared(center, pos);
        if nearest.is_none_or(|(best, _)| d < best) {
            nearest = Some((d, entity));
        }
    }
    let Some((_, target)) = nearest else {
        return;
    };
    let kind = target.kind(&*host).map(|k| k.id(&*host));
    if let Some(new_kind) = kind.as_deref().and_then(effects::swapped_kind) {
        if let (Some(pos), Some([yaw, pitch])) = (target.position(&*host), target.rotation(&*host))
        {
            let mut nbt = Compound::default();
            let rotation = vec![Tag::Float(yaw.to_bits()), Tag::Float(pitch.to_bits())];
            nbt.insert("Rotation".into(), Tag::List(rotation));
            host.summon(dimension, new_kind, pos, nbt);
            target.discard(host);
        }
    } else if let Some(living) = host.living(target) {
        for dose in CONTAGIOUS {
            let Some(key) = host.effect_key(dose.name) else {
                continue;
            };
            let effect = ActiveEffect::new(key, dose.ticks, amplifier, false, true, true);
            living.add_effect(host, &effect);
        }
    }
}

fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}
