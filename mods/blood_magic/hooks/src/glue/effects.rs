use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use blood_magic::alchemy::effects;
use blood_magic::world::{Active, Body, Class, Pos, View, World};
use mod_api::{
    EffectKey, EnderEntityTeleportEvent, EnderPearlTeleportEvent, EntityRef, EntityTickPreEvent,
    Flow, LevelRandomHost, LivingEntityView, LivingIncomingDamageEvent, LivingJumpPowerEvent,
    LivingSpeedEvent, PlayerLoggedInEvent, Registrar, ServerHost,
};
use rekkit_hooks::Game;

use super::acts;

const POTIONS: [&str; 17] = [
    effects::DROWNING,
    effects::BOOST,
    effects::PROJECTILE_PROTECT,
    effects::INHIBIT,
    effects::FLIGHT,
    effects::RECIPROCATION,
    effects::FLAME_CLOAK,
    effects::ICE_CLOAK,
    effects::HEAVY_HEART,
    effects::FIRE_FUSE,
    effects::PLANAR_BINDING,
    effects::SOUL_FRAY,
    effects::SOUL_HARDEN,
    effects::DEAF,
    effects::FEATHER_FALL,
    effects::DEMON_CLOAK,
    effects::AMPHIBIAN,
];

const FIRE_SAFE: [&str; 2] = ["minecraft:blaze", "minecraft:magma_cube"];

#[derive(Default)]
struct State {
    ice: Option<Pos>,
    flying: bool,
    bound: bool,
}

static KEYS: OnceLock<Vec<EffectKey>> = OnceLock::new();

static STATE: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());

type Hit = (Vec<Active>, f32);

static OWED: Mutex<BTreeMap<u32, Vec<Hit>>> = Mutex::new(BTreeMap::new());

const OWED_MOST: usize = 1024;

pub fn register(r: &mut dyn Registrar) {
    let keys: Vec<EffectKey> = POTIONS
        .iter()
        .map(|id| r.effect_key(&format!("blood_magic:{id}")))
        .collect();
    let _ = KEYS.set(keys);
}

fn key(id: &str) -> Option<EffectKey> {
    let at = POTIONS.iter().position(|potion| *potion == id)?;
    KEYS.get()?.get(at).copied()
}

fn level_of(living: &dyn LivingEntityView, id: &str) -> Option<i32> {
    living.effect(key(id)?).map(|effect| effect.amplifier)
}

pub fn jump_power(event: &mut LivingJumpPowerEvent<'_>) {
    event.power = effects::jump_power(
        level_of(event.living, effects::BOOST),
        level_of(event.living, effects::HEAVY_HEART).is_some(),
        event.power,
    );
}

pub fn speed(event: &mut LivingSpeedEvent<'_>) {
    if event.kind == "minecraft:player" {
        event.speed = effects::ground_speed(level_of(event.living, effects::BOOST), event.speed);
    }
}

pub fn hit(event: &LivingIncomingDamageEvent<'_>, level: &mut dyn LevelRandomHost) -> Flow {
    let Some(hit) = level.hit_mut() else {
        return Flow::Continue;
    };
    let held = |id: &str| {
        let effect = hit.victim()?.effect(key(id)?)?;
        Some(Active {
            id: id.to_string(),
            amplifier: effect.amplifier,
            ticks: effect.duration,
        })
    };
    let source = event.source;

    if source.direct != 0
        && source.direct != source.causing
        && held(effects::PROJECTILE_PROTECT).is_some()
    {
        return Flow::Cancel;
    }
    let Ok(attacker) = u32::try_from(source.causing) else {
        return Flow::Continue;
    };
    if attacker == 0 {
        return Flow::Continue;
    }
    let cloaks: Vec<Active> = [effects::RECIPROCATION, effects::FLAME_CLOAK]
        .into_iter()
        .filter_map(held)
        .collect();
    if !cloaks.is_empty()
        && let Ok(mut owed) = OWED.lock()
    {
        if owed.len() >= OWED_MOST {
            owed.clear();
        }
        let hits = owed.entry(attacker).or_default();
        hits.push((cloaks, event.container.new_damage()));
    }
    Flow::Continue
}

fn answer(host: &mut dyn ServerHost, attacker: EntityRef, hits: Vec<Hit>) {
    let (Some(level), Some(body)) = (attacker.level(&*host), acts::body(&*host, attacker)) else {
        return;
    };
    let fire_safe = attacker.fire_immune(&*host) == Some(true)
        || body.effect(effects::FIRE_RESISTANCE).is_some();
    let now = Game::at(host, level).game_time();
    let acts = acts::with_budget(now, |budget| {
        let mut engine = acts::view(&mut *host, level);
        let mut world = World::new(&mut engine, budget, now as u64);
        for (cloaks, damage) in hits {
            effects::reciprocate(&mut world, &body, &cloaks, damage);
            effects::flame_retaliation(&mut world, &body, &cloaks, fire_safe);
        }
        world.finish()
    });
    acts::carry_out(host, level, acts);
}

pub fn ender_teleport(event: &EnderEntityTeleportEvent<'_>) -> Flow {
    match STATE.lock() {
        Ok(state) if state.get(&event.entity).is_some_and(|s| s.bound) => Flow::Cancel,
        _ => Flow::Continue,
    }
}

pub fn pearl_teleport(host: &dyn ServerHost, event: &EnderPearlTeleportEvent<'_>) -> Flow {
    let body = acts::body(host, event.owner);
    if body.is_some_and(|body| !effects::may_teleport(&body.effects)) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub fn entity_tick_pre(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    let Some(keys) = KEYS.get() else {
        return;
    };
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let owed = OWED.lock().ok().and_then(|mut o| o.remove(&entity.id()));
    if let Some(hits) = owed {
        answer(host, entity, hits);
    }
    let holds = host
        .living(entity)
        .and_then(|living| living.effects(&*host))
        .is_some_and(|effects| effects.iter().any(|e| keys.contains(&e.id)));
    let tracked = STATE.lock().is_ok_and(|s| s.contains_key(&entity.id()));
    if holds || tracked {
        run(host, entity);
    }
}

fn run(host: &mut dyn ServerHost, entity: EntityRef) {
    let id = entity.id();
    let Some(level) = entity.level(&*host) else {
        return;
    };
    let Some([x, y, z]) = entity.position(&*host) else {
        return;
    };
    let tick = entity
        .tick_count(&*host)
        .and_then(|t| u64::try_from(t).ok())
        .unwrap_or(0);
    let now = Game::at(host, level).game_time();
    let found = acts::with_budget(now, |budget| {
        let mut engine = acts::view(&mut *host, level);

        let body = engine
            .bodies([x - 1.0, y - 1.0, z - 1.0], [x + 1.0, y + 1.0, z + 1.0])
            .into_iter()
            .find(|b| b.id == id)?;

        let mut state = STATE
            .lock()
            .ok()
            .and_then(|mut s| s.remove(&id))
            .unwrap_or_default();
        let mut world = World::new(&mut engine, budget, tick);
        let fire_safe = |b: &Body| {
            FIRE_SAFE.contains(&&*b.kind) || b.effect(effects::FIRE_RESISTANCE).is_some()
        };
        state.bound = !effects::may_teleport(&body.effects);
        state.ice = effects::tick(
            &mut world,
            &body,
            &body.effects,
            body.motion[1],
            &fire_safe,
            state.ice,
        );
        if body.class == Class::Player {
            state.flying = effects::flight(&mut world, &body, &body.effects, state.flying);
        }
        Some((world.finish(), state))
    });
    let Some((acts, state)) = found else {
        return;
    };
    acts::carry_out(host, level, acts);
    if !(state.ice.is_some() || state.flying || state.bound) {
        return;
    }
    if let Ok(mut s) = STATE.lock() {
        s.insert(id, state);
    }
}

pub fn player_logged_in(host: &mut dyn ServerHost, event: &PlayerLoggedInEvent<'_>) {
    let Some(player) = host.player(event.player) else {
        return;
    };
    if let Ok(mut s) = STATE.lock() {
        s.entry(player.entity().id()).or_default().flying = true;
    }
    run(host, player.entity());
}

pub fn stopped() {
    if let Ok(mut s) = STATE.lock() {
        s.clear();
    }
    if let Ok(mut o) = OWED.lock() {
        o.clear();
    }
}
