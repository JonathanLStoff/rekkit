use super::saved;
use super::{CULTIST_CLERIC, CULTIST_KNIGHT, GIANT_BOSS, GOLEM, PORTAL, PRAETOR, PREFIX, WARDEN};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack as Engine;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub(super) const ENRAGE_CAP: f32 = 35.0;
const ENRAGE_TICKS: i32 = 200;
const REGEN_EVERY: u32 = 30;
const VIEW_RANGE: f64 = 64.0;
const GIANT_RANGE: f64 = 48.0;
const SCALE_CAP: u32 = 5;
const HEALTH_PER_PLAYER: f64 = 0.2;
const DAMAGE_PER_PLAYER: f64 = 0.1;
const ESSENCE_ELDRITCH: &str = "thaumrust_4:eldritch_eye";
const BAG: &str = "thaumrust_4:rare_treasure_bag";
const MAX_HEALTH: &str = "minecraft:max_health";
const ATTACK: &str = "minecraft:attack_damage";
pub(super) const NAUSEA: &str = "minecraft:nausea";
const STRENGTH: &str = "minecraft:strength";
const RESISTANCE: &str = "minecraft:resistance";
static DUST: OnceLock<ParticleKey> = OnceLock::new();

#[derive(Clone, Copy, Default, ::serde::Serialize, ::serde::Deserialize)]
#[serde(default)]
pub(super) struct Boss {
    pub anger: u32,
    pub regen: u32,
    pub enrage: f32,
    pub breaking: bool,
    pub title: u8,
    pub timer: u32,
    pub shield: f32,
    pub frenzy: u32,
    pub spent: bool,
    pub headless: bool,
    pub charge: u32,
    pub home: Option<[f64; 3]>,
    pub charging: bool,
    pub stage: u32,
    pub pulse: u32,
    pub scaled: bool,
}

#[derive(Clone, Copy, Default)]
struct Mirror {
    boss: Boss,
    health: f32,
}

static MIRROR: Mutex<Option<HashMap<u32, Mirror>>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    let _ = DUST.set(r.particle_key("minecraft:dust"));
}

fn with_mirror<T>(f: impl FnOnce(&mut HashMap<u32, Mirror>) -> T) -> Option<T> {
    let mut guard = MIRROR.lock().ok()?;
    Some(f(guard.get_or_insert_with(HashMap::new)))
}

pub(super) fn is_boss(kind: &str) -> bool {
    matches!(kind, WARDEN | GOLEM | PRAETOR | GIANT_BOSS | PORTAL)
}

pub(super) fn bar_id(id: u32) -> String {
    format!("{PREFIX}boss_{id}")
}

pub(super) fn load(host: &mut dyn ServerHost, id: u32) -> Boss {
    with_mirror(|map| map.get(&id).map(|m| m.boss))
        .flatten()
        .unwrap_or_else(|| saved::read(host, id).boss)
}

pub(super) fn store(host: &mut dyn ServerHost, id: u32, boss: Boss, health: f32) {
    let mut saved = saved::read(host, id);
    saved.boss = boss;
    saved::write(host, id, saved);
    with_mirror(|map| map.insert(id, Mirror { boss, health }));
}

pub(super) fn set_title(host: &mut dyn ServerHost, id: u32, names: usize) -> Boss {
    let mut boss = saved::read(host, id).boss;
    boss.title = saved::roll(host, id, names as u32).unwrap_or(0) as u8;
    boss
}

pub(super) fn dust(host: &mut dyn ServerHost, near: EntityRef, at: [f64; 3], colour: [f32; 3]) {
    if let (Some(&key), Some(level)) = (DUST.get(), near.level(host)) {
        let look = ParticleOptions::dust(key, colour, 1.0);
        level.send_particles(host, &look, None, at, [0.0; 3], 0.0, 1);
    }
}

pub(super) fn near_kind(
    host: &mut dyn ServerHost,
    me: EntityRef,
    centre: [f64; 3],
    range: f64,
    kinds: &[String],
) -> Vec<EntityRef> {
    let Some(level) = me.level(host) else {
        return Vec::new();
    };
    let found = level
        .entities_in(host, centre.map(|v| v - range), centre.map(|v| v + range))
        .unwrap_or_default();
    let mut out = Vec::new();
    for other in found {
        if other == me {
            continue;
        }
        let wanted = other
            .kind(host)
            .is_some_and(|k| kinds.iter().any(|kind| k.id(host) == *kind));
        let inside = other
            .distance_to_sqr(host, centre)
            .is_some_and(|d| d <= range * range);
        if wanted && inside {
            out.push(other);
        }
    }
    out
}

pub(super) fn players_within(
    host: &mut dyn ServerHost,
    me: EntityRef,
    centre: [f64; 3],
    range: f64,
) -> Vec<EntityRef> {
    let Some(level) = me.level(host) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for player in level.online_players(host).unwrap_or_default() {
        let entity = player.entity();
        if entity
            .distance_to_sqr(host, centre)
            .is_some_and(|d| d <= range * range)
        {
            out.push(entity);
        }
    }
    out
}

pub(super) fn hit(id: u32, kind: &str, event: &mut LivingIncomingDamageEvent<'_>) {
    let original = event.container.new_damage();
    let mut damage = original.min(ENRAGE_CAP);
    with_mirror(|map| {
        let Some(mirror) = map.get_mut(&id) else {
            return;
        };
        let boss = &mut mirror.boss;
        if boss.frenzy > 0 {
            damage = 0.0;
        } else if kind == GOLEM && !boss.headless && damage >= mirror.health {
            boss.breaking = true;
            damage = 0.0;
        } else {
            if kind == WARDEN {
                let absorbed = boss.shield.min(damage);
                boss.shield -= absorbed;
                damage -= absorbed;
                if damage >= mirror.health && !boss.spent {
                    boss.spent = true;
                    boss.frenzy = 150;
                    damage = 0.0;
                }
            }
            if original > ENRAGE_CAP && boss.anger == 0 {
                boss.enrage = original;
            }
        }
    });
    event.container.set_new_damage(damage);
}

pub(super) fn drops(
    host: &mut dyn ServerHost,
    id: u32,
    kind: &str,
    event: &mut LivingDropsEvent<'_>,
) {
    let Some(me) = host.entity(id) else {
        return;
    };
    let Some(at) = me.position(host) else {
        return;
    };
    let items = match kind {
        GIANT_BOSS => {
            let giant = [format!("{PREFIX}{GIANT_BOSS}")];
            if !near_kind(host, me, at, GIANT_RANGE, &giant).is_empty() {
                return;
            }
            vec![(ESSENCE_ELDRITCH, 3)]
        }
        PRAETOR => vec![(BAG, 2)],
        PORTAL => vec![(ESSENCE_ELDRITCH, 3)],
        _ => vec![(ESSENCE_ELDRITCH, 3), (BAG, 2)],
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    for (key, damage) in items {
        if let Some(item) = game.engine(&Engine {
            item: key.into(),
            count: 1,
            damage,
            extra: None,
        }) {
            event
                .drops
                .push(ItemDrop::new(item, at, [0.0, 0.5, 0.0], 10));
        }
    }
}

pub(super) fn common(
    host: &mut dyn ServerHost,
    id: u32,
    boss: &mut Boss,
    attack: f64,
) -> Option<f32> {
    let entity = host.entity(id)?;
    let living = host.living(entity)?;
    let level = entity.level(host)?;
    let centre = entity.position(host).unwrap_or([0.0; 3]);
    if !boss.scaled {
        boss.scaled = true;
        let near = players_within(host, entity, centre, VIEW_RANGE).len() as u32;
        let extra = f64::from(near.saturating_sub(1).min(SCALE_CAP));
        if extra > 0.0 {
            if let (Some(max), Some(now)) = (living.max_health(&*host), living.health(&*host)) {
                living.set_attribute_base(
                    host,
                    MAX_HEALTH,
                    f64::from(max) * (1.0 + HEALTH_PER_PLAYER * extra),
                );
                living.heal(host, (f64::from(now) * HEALTH_PER_PLAYER * extra) as f32);
            }
            if attack > 0.0 {
                living.set_attribute_base(host, ATTACK, attack * (1.0 + DAMAGE_PER_PLAYER * extra));
            }
        }
    }
    let health = living.health(&*host)?;
    let max = living.max_health(&*host)?;
    if host.boss_bar(&bar_id(id)).is_none()
        && let Ok(Some(bar)) = host.create_boss_bar(&bar_id(id), Text::literal("Eldritch"))
    {
        bar.set_max(host, max.round() as i32);
    }
    if let Some(bar) = host.boss_bar(&bar_id(id)) {
        bar.set_value(host, health.round() as i32);
        for player in level.online_players(host).unwrap_or_default() {
            let near = player.entity().position(host).is_some_and(|at| {
                let d = [at[0] - centre[0], at[1] - centre[1], at[2] - centre[2]];
                d.iter().map(|v| v * v).sum::<f64>() <= VIEW_RANGE * VIEW_RANGE
            });
            if near {
                bar.add_player(host, player);
            } else {
                bar.remove_player(host, player);
            }
        }
    }
    if boss.enrage > 0.0 {
        let hurt = boss.enrage;
        boss.enrage = 0.0;
        boss.anger = ENRAGE_TICKS as u32;
        for (key, level) in [
            (NAUSEA, (hurt / 15.0) as i32),
            (STRENGTH, (hurt / 40.0) as i32),
            (RESISTANCE, (hurt / 40.0) as i32),
        ] {
            if let Some(effect) = host.effect_key(key) {
                let _ = living.add_effect(
                    host,
                    &ActiveEffect::new(effect, ENRAGE_TICKS, level, false, true, true),
                );
            }
        }
    }
    boss.anger = boss.anger.saturating_sub(1);
    boss.regen += 1;
    if boss.regen >= REGEN_EVERY {
        boss.regen = 0;
        living.heal(host, 1.0);
    }
    Some(health)
}

pub(super) fn close(host: &mut dyn ServerHost, id: u32) {
    if let Some(bar) = host.boss_bar(&bar_id(id)) {
        bar.remove(host);
    }
    with_mirror(|map| map.remove(&id));
}

#[allow(dead_code)]
pub fn spawn(host: &mut dyn ServerHost, kind: &str, at: [f64; 3]) -> bool {
    let Some(game) = Game::new(host) else {
        return false;
    };
    let kind = format!("{PREFIX}{kind}");
    game.level
        .spawn_mob(&mut *game.host, &kind, at, SpawnReason::Event);
    true
}

pub(super) fn cultist_ids() -> [String; 3] {
    [
        format!("{PREFIX}{CULTIST_KNIGHT}"),
        format!("{PREFIX}{CULTIST_CLERIC}"),
        format!("{PREFIX}{PRAETOR}"),
    ]
}

pub fn forget() {
    if let Ok(mut map) = MIRROR.lock() {
        *map = None;
    }
}
