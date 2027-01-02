use super::{close_bar, distance_sqr, kind_of, leash_home, open_bar, sync_bar, sync_viewers};
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

pub const HEAD: &str = "lich";
pub const SPAWN_RANGE: f64 = 50.0;
const KIND: &str = "twilight_forust:lich";
const MINION: &str = "twilight_forust:lich_minion";
const BOLT: &str = "twilight_forust:lich_bolt";
const BOMB: &str = "twilight_forust:lich_bomb";
const NAME: &str = "Twilight Lich";
const MAX_HEALTH: f32 = 100.0;
const LEASH: [f64; 3] = [16.0, 8.0, 16.0];
const SHIELD: i32 = 5;
const MINIONS: i32 = 9;
const MAX_CLONES: usize = 2;
const MAX_MINIONS: usize = 3;
const CLONE_PERIOD: u32 = 60;
const SUMMON_PERIOD: u32 = 15;
const POP_HALF: [f64; 3] = [16.0, 8.0, 16.0];
const POPPABLE: [&str; 6] = [
    "minecraft:zombie",
    "minecraft:skeleton",
    "minecraft:creeper",
    "minecraft:spider",
    "minecraft:cave_spider",
    "twilight_forust:swarm_spider",
];
const REACH: f64 = 20.0;
const CLOSE: f64 = 2.0;
const MELEE: f32 = 6.0;
const SHOT_DAMAGE: f32 = 6.0;
const BOMB_DAMAGE: f32 = 4.0;
const LAUNCH: f64 = 0.5;
const LOB: f64 = 0.4;
const SHOT_LIFE: u32 = 100;
const REFLECT_LIFE: u32 = 40;
const SHOT_HIT: f64 = 1.2;
const BOMB_HIT_FLAT: f64 = 1.5;
const BOMB_HIT_UP: f64 = 2.0;
const MELEE_COOLDOWN: u32 = 20;
const TELEPORT_COOLDOWN: u32 = 20;
const BOLT_COOLDOWN: u32 = 100;
const SECOND_BOLT_COOLDOWN: u32 = 60;
const REFLECT_REACH: f64 = 3.0;
const REFLECT_SPEED: f64 = 1.5;

#[derive(Clone)]
struct Lich {
    home: [f64; 3],
    shield: i32,
    minions: i32,
    clone: bool,
    tick: u32,
    cooldown: u32,
    clone_timer: u32,
    bolt_next: bool,
    teleport_to: Option<u32>,
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Clone,
    Minion,
    Shot,
}

#[derive(Clone, Copy)]
struct Shot {
    age: u32,
    reflected: bool,
    bounced: bool,
    bomb: bool,
}

static LICHES: Mutex<Option<HashMap<u32, Lich>>> = Mutex::new(None);
static OWNED: Mutex<Option<HashMap<u32, (u32, Role)>>> = Mutex::new(None);
static SHOTS: Mutex<Option<HashMap<u32, Shot>>> = Mutex::new(None);

pub(super) fn clear() {
    if let Ok(mut m) = LICHES.lock() {
        *m = None;
    }
    if let Ok(mut m) = OWNED.lock() {
        *m = None;
    }
    if let Ok(mut m) = SHOTS.lock() {
        *m = None;
    }
}

fn lich_get(id: u32) -> Option<Lich> {
    LICHES
        .lock()
        .ok()?
        .get_or_insert_with(HashMap::new)
        .get(&id)
        .cloned()
}

fn lich_exists(id: u32) -> bool {
    LICHES
        .lock()
        .ok()
        .is_some_and(|mut map| map.get_or_insert_with(HashMap::new).contains_key(&id))
}

fn lich_put(id: u32, lich: Lich) {
    if let Ok(mut map) = LICHES.lock() {
        map.get_or_insert_with(HashMap::new).insert(id, lich);
    }
}

fn lich_drop(id: u32) {
    if let Ok(mut map) = LICHES.lock() {
        map.get_or_insert_with(HashMap::new).remove(&id);
    }
}

fn owner_of(child: u32) -> Option<(u32, Role)> {
    OWNED
        .lock()
        .ok()?
        .get_or_insert_with(HashMap::new)
        .get(&child)
        .copied()
}

fn adopt(child: u32, owner: u32, role: Role) {
    if let Ok(mut map) = OWNED.lock() {
        map.get_or_insert_with(HashMap::new)
            .insert(child, (owner, role));
    }
}

fn release(child: u32) {
    if let Ok(mut map) = OWNED.lock() {
        map.get_or_insert_with(HashMap::new).remove(&child);
    }
}

fn owned(owner: u32, role: Role) -> Vec<u32> {
    OWNED
        .lock()
        .ok()
        .map(|mut map| {
            map.get_or_insert_with(HashMap::new)
                .iter()
                .filter(|(_, (o, r))| *o == owner && *r == role)
                .map(|(child, _)| *child)
                .collect()
        })
        .unwrap_or_default()
}

fn children(host: &mut dyn ServerHost, owner: u32, role: Role) -> Vec<u32> {
    owned(owner, role)
        .into_iter()
        .filter(|&child| {
            let alive = host.entity(child).is_some();
            if !alive {
                release(child);
            }
            alive
        })
        .collect()
}

fn discard_children(host: &mut dyn ServerHost, owner: u32, role: Role) {
    for child in owned(owner, role) {
        if let Some(part) = host.entity(child) {
            part.discard(host);
        }
        release(child);
        shot_drop(child);
    }
}

fn shot_get(id: u32) -> Option<Shot> {
    SHOTS
        .lock()
        .ok()?
        .get_or_insert_with(HashMap::new)
        .get(&id)
        .copied()
}

fn shot_put(id: u32, shot: Shot) {
    if let Ok(mut map) = SHOTS.lock() {
        map.get_or_insert_with(HashMap::new).insert(id, shot);
    }
}

fn shot_drop(id: u32) {
    if let Ok(mut map) = SHOTS.lock() {
        map.get_or_insert_with(HashMap::new).remove(&id);
    }
}

fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

fn load(host: &mut dyn ServerHost, entity: EntityRef, here: [f64; 3]) -> Option<Lich> {
    let nbt = entity.nbt(host).unwrap_or_default();
    if int(&nbt, "ShadowClone") == Some(1) {
        return None;
    }
    let fresh = int(&nbt, "ShieldStrength").is_none();
    if let (true, Some(living)) = (fresh, host.living(entity)) {
        living.set_health(host, MAX_HEALTH);
    }
    let axis = |key: &str, fallback: f64| int(&nbt, key).map_or(fallback, f64::from);
    Some(Lich {
        home: if fresh {
            here
        } else {
            [
                axis("HomeX", here[0]),
                axis("HomeY", here[1]),
                axis("HomeZ", here[2]),
            ]
        },
        shield: int(&nbt, "ShieldStrength").unwrap_or(SHIELD),
        minions: int(&nbt, "MinionsToSummon").unwrap_or(MINIONS),
        clone: false,
        tick: 0,
        cooldown: 0,
        clone_timer: CLONE_PERIOD,
        bolt_next: true,
        teleport_to: None,
    })
}

fn save(host: &mut dyn ServerHost, entity: EntityRef, lich: &Lich) {
    let mut nbt = Compound::default();
    nbt.insert("ShieldStrength".into(), Tag::Int(lich.shield));
    nbt.insert("MinionsToSummon".into(), Tag::Int(lich.minions));
    nbt.insert("ShadowClone".into(), Tag::Int(0));
    nbt.insert("HomeX".into(), Tag::Int(lich.home[0].round() as i32));
    nbt.insert("HomeY".into(), Tag::Int(lich.home[1].round() as i32));
    nbt.insert("HomeZ".into(), Tag::Int(lich.home[2].round() as i32));
    entity.merge_nbt(host, nbt);
}

fn no_ai(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    entity
        .nbt(host)
        .is_some_and(|nbt| matches!(nbt.get(&"NoAI".into()), Some(Tag::Byte(value)) if *value != 0))
}

fn dimension(host: &mut dyn ServerHost, entity: EntityRef) -> &'static str {
    entity
        .level(host)
        .map(|level| level.dimension_id())
        .unwrap_or_default()
}

fn teleport(host: &mut dyn ServerHost, entity: EntityRef, at: [f64; 3], roll: u32) {
    let Some(level) = entity.level(host) else {
        return;
    };
    let base = at.map(|v| v.floor() as i32);
    for step in 0..81u32 {
        let index = (roll + step) % 81;
        let feet = [
            base[0] + (index % 9) as i32 - 4,
            base[1],
            base[2] + (index / 9) as i32 - 4,
        ];
        if stands(host, level, feet) {
            entity.teleport_to(
                host,
                [
                    f64::from(feet[0]) + 0.5,
                    f64::from(feet[1]),
                    f64::from(feet[2]) + 0.5,
                ],
                None,
            );
            return;
        }
    }
}

fn stands(host: &mut dyn ServerHost, level: LevelRef, feet: [i32; 3]) -> bool {
    solid(host, level, [feet[0], feet[1] - 1, feet[2]])
        && !solid(host, level, feet)
        && !solid(host, level, [feet[0], feet[1] + 1, feet[2]])
}

fn solid(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(key) = level.block(&*host, pos) else {
        return false;
    };
    let id = key.id(&*host);
    !(id.ends_with("air") || id.ends_with("water") || id.ends_with("lava"))
}

pub(super) fn reflect(host: &mut dyn ServerHost, shot: u32, pos: [f64; 3]) {
    let Some(mut record) = shot_get(shot) else {
        return;
    };
    let Some(bolt) = host.entity(shot) else {
        return;
    };
    let Some(level) = bolt.level(host) else {
        return;
    };
    let players = level.online_players(host).unwrap_or_default();
    let Some(player) = players.into_iter().find(|player| {
        player
            .entity()
            .position(host)
            .is_some_and(|at| distance_sqr(at, pos) <= REFLECT_REACH * REFLECT_REACH)
    }) else {
        return;
    };
    let Some(look) = player.entity().view_vector(host) else {
        return;
    };
    bolt.set_velocity(host, look.map(|c| c * REFLECT_SPEED));
    record.reflected = true;
    record.bounced = true;
    shot_put(shot, record);
}

fn melee(host: &mut dyn ServerHost, victim: EntityRef, attacker: EntityRef) {
    let _ = victim.hurt(
        host,
        "minecraft:mob_attack",
        MELEE,
        Some(attacker),
        Some(attacker),
    );
}

fn fire(
    host: &mut dyn ServerHost,
    owner: u32,
    entity: EntityRef,
    here: [f64; 3],
    at: [f64; 3],
    bomb: bool,
) {
    let offset = [at[0] - here[0], at[1] - here[1], at[2] - here[2]];
    let length = offset.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-6);
    let mut velocity = offset.map(|c| c / length * LAUNCH);
    if bomb {
        velocity[1] += LOB;
    }
    let dim = dimension(host, entity);
    let kind = if bomb { BOMB } else { BOLT };
    let spawn = [here[0], here[1] + 1.5, here[2]];
    if let Some(shot) = host.summon(dim, kind, spawn, Compound::default()) {
        adopt(shot, owner, Role::Shot);
        shot_put(
            shot,
            Shot {
                age: 0,
                reflected: false,
                bounced: false,
                bomb,
            },
        );
        if let Some(part) = host.entity(shot) {
            part.set_velocity(host, velocity);
        }
    }
}

fn summon_minion(host: &mut dyn ServerHost, owner: u32, entity: EntityRef, at: [f64; 3]) {
    let dim = dimension(host, entity);
    if let Some(minion) = host.summon(dim, MINION, at, Compound::default()) {
        adopt(minion, owner, Role::Minion);
    }
}

fn spawn_clone(host: &mut dyn ServerHost, owner: u32, entity: EntityRef, at: [f64; 3]) {
    let dim = dimension(host, entity);
    let mut nbt = Compound::default();
    nbt.insert("ShadowClone".into(), Tag::Int(1));
    if let Some(clone) = host.summon(dim, KIND, at, nbt) {
        adopt(clone, owner, Role::Clone);
        lich_put(
            clone,
            Lich {
                home: at,
                shield: 0,
                minions: 0,
                clone: true,
                tick: 0,
                cooldown: 0,
                clone_timer: CLONE_PERIOD,
                bolt_next: true,
                teleport_to: None,
            },
        );
    }
}

fn pop(host: &mut dyn ServerHost, level: LevelRef, here: [f64; 3]) {
    let min = [0, 1, 2].map(|axis| here[axis] - POP_HALF[axis]);
    let max = [0, 1, 2].map(|axis| here[axis] + POP_HALF[axis]);
    let Some(mobs) = level.entities_in(host, min, max) else {
        return;
    };
    for mob in mobs {
        if kind_of(host, mob).is_some_and(|kind| POPPABLE.contains(&kind.as_str())) {
            mob.discard(host);
            return;
        }
    }
}

pub(super) fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    let victim = event.entity as u32;
    let Some(mut lich) = lich_get(victim) else {
        if event.kind == "twilight_forust:lich" {
            event.container.set_new_damage(0.0);
        }
        return;
    };
    if lich.clone {
        event.container.set_new_damage(0.0);
        return;
    }
    let causing = event.source.causing;
    let direct = event.source.direct;
    if lich.shield > 0 {
        event.container.set_new_damage(0.0);
        let returned = direct != 0 && shot_get(direct as u32).is_some_and(|shot| shot.reflected);
        if returned {
            lich.shield -= 1;
        }
    } else if causing != 0 && (lich.minions > 0 || lich.tick.is_multiple_of(4)) {
        lich.teleport_to = Some(causing as u32);
    }
    lich_put(victim, lich);
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        if lich_get(id).is_some_and(|lich| !lich.clone) {
            close_bar(host, id);
        }
        lich_drop(id);
        discard_children(host, id, Role::Clone);
        discard_children(host, id, Role::Minion);
        return;
    };
    let Some(here) = entity.position(host) else {
        return;
    };
    let Some(mut lich) = lich_get(id).or_else(|| load(host, entity, here)) else {
        entity.discard(host);
        return;
    };
    if !lich.clone && no_ai(host, entity) {
        return;
    }
    lich.tick = lich.tick.wrapping_add(1);
    if lich.clone {
        clone_tick(host, id, entity, lich);
    } else {
        main_tick(host, id, entity, here, lich);
    }
}

fn clone_tick(host: &mut dyn ServerHost, id: u32, entity: EntityRef, lich: Lich) {
    let master = owner_of(id)
        .filter(|(_, role)| *role == Role::Clone)
        .map(|(master, _)| master)
        .filter(|&master| lich_exists(master) && host.entity(master).is_some());
    let Some(master) = master else {
        release(id);
        lich_drop(id);
        entity.discard(host);
        return;
    };
    let target = host
        .entity(master)
        .and_then(|owner| host.mob(owner))
        .and_then(|mob| mob.target(host));
    if let (Some(target), Some(mob)) = (target, host.mob(entity)) {
        mob.set_brain_target(host, Some(target));
    }
    lich_put(id, lich);
}

fn main_tick(
    host: &mut dyn ServerHost,
    id: u32,
    entity: EntityRef,
    here: [f64; 3],
    mut lich: Lich,
) {
    let key = id;
    open_bar(host, key, NAME, MAX_HEALTH);
    let health = host
        .living(entity)
        .and_then(|living| living.health(host))
        .unwrap_or(MAX_HEALTH);
    sync_bar(host, key, health);
    if let Some(level) = entity.level(host) {
        sync_viewers(host, key, level, here);
    }
    if leash_home(host, entity, lich.home, here, LEASH) {
        lich.teleport_to = None;
    }
    if let Some(at) = lich
        .teleport_to
        .take()
        .and_then(|from| host.entity(from))
        .and_then(|source| source.position(host))
    {
        teleport(host, entity, at, lich.tick);
    }

    let phase = if lich.shield > 0 {
        1
    } else if lich.minions > 0 {
        2
    } else {
        3
    };
    if phase != 1 {
        discard_children(host, id, Role::Clone);
    }
    let clones = children(host, id, Role::Clone).len();
    let minions = children(host, id, Role::Minion).len();
    lich.cooldown = lich.cooldown.saturating_sub(1);

    let target = host
        .mob(entity)
        .and_then(|mob| mob.target(host))
        .map(LivingRef::entity);
    let target_at = target.and_then(|victim| victim.position(host));
    let aim = target_at.unwrap_or(here);
    let close = target_at
        .is_some_and(|at| (here[0] - at[0]).powi(2) + (here[2] - at[2]).powi(2) <= CLOSE * CLOSE);
    let reachable = target_at.is_some_and(|at| distance_sqr(here, at) <= REACH * REACH);

    match phase {
        1 => {
            if let (true, Some(level)) =
                (lich.tick.is_multiple_of(SUMMON_PERIOD), entity.level(host))
            {
                pop(host, level, here);
            }
            lich.clone_timer = lich.clone_timer.saturating_sub(1);
            if lich.clone_timer == 0 {
                lich.clone_timer = CLONE_PERIOD;
                teleport(host, entity, aim, lich.tick);
                if clones < MAX_CLONES {
                    spawn_clone(host, id, entity, aim);
                }
            }
            if target.is_some() && lich.cooldown == 0 && reachable {
                fire(host, id, entity, here, aim, !lich.bolt_next);
                lich.bolt_next = !lich.tick.is_multiple_of(3);
                lich.cooldown = BOLT_COOLDOWN;
            }
        }
        2 => {
            if lich.tick.is_multiple_of(SUMMON_PERIOD) && minions < MAX_MINIONS && lich.minions > 0
            {
                summon_minion(host, id, entity, aim);
                lich.minions -= 1;
            }
            if target.is_some() && lich.cooldown == 0 {
                if close {
                    if let Some(victim) = target {
                        melee(host, victim, entity);
                    }
                    lich.cooldown = MELEE_COOLDOWN;
                } else if reachable {
                    fire(host, id, entity, here, aim, !lich.bolt_next);
                    lich.bolt_next = lich.tick.is_multiple_of(2);
                    lich.cooldown = SECOND_BOLT_COOLDOWN;
                } else {
                    teleport(host, entity, aim, lich.tick);
                    lich.cooldown = TELEPORT_COOLDOWN;
                }
            }
        }
        _ => {
            if let (Some(victim), true, 0) = (target, close, lich.cooldown) {
                melee(host, victim, entity);
                lich.cooldown = MELEE_COOLDOWN;
            }
        }
    }

    save(host, entity, &lich);
    lich_put(id, lich);
}

pub fn minion_tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        release(id);
        return;
    };
    let owner = owner_of(id)
        .filter(|(_, role)| *role == Role::Minion)
        .map(|(owner, _)| owner)
        .filter(|&owner| lich_exists(owner) && host.entity(owner).is_some());
    let Some(owner) = owner else {
        if owner_of(id).is_some() {
            release(id);
            entity.discard(host);
        }
        return;
    };
    let target = host
        .entity(owner)
        .and_then(|lich| host.mob(lich))
        .and_then(|mob| mob.target(host));
    if let (Some(target), Some(mob)) = (target, host.mob(entity)) {
        mob.set_brain_target(host, Some(target));
    }
}

pub fn shot_tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        release(id);
        shot_drop(id);
        return;
    };
    let owner = owner_of(id).map(|(owner, _)| owner);
    let owner_entity = owner.and_then(|owner| host.entity(owner));
    let (Some(mut shot), Some(_)) = (shot_get(id), owner_entity) else {
        entity.discard(host);
        release(id);
        shot_drop(id);
        return;
    };
    shot.age += 1;
    if shot.reflected && !shot.bounced {
        if let Some(velocity) = entity.velocity(host) {
            entity.set_velocity(host, velocity.map(|c| -c));
        }
        shot.bounced = true;
    }
    let life = if shot.reflected {
        REFLECT_LIFE
    } else {
        SHOT_LIFE
    };
    let mut done = shot.age > life;
    if !done && !shot.reflected {
        let target = owner_entity
            .and_then(|lich| host.mob(lich))
            .and_then(|mob| mob.target(host))
            .map(LivingRef::entity);
        if let (Some(victim), Some(here), Some(at)) = (
            target,
            entity.position(host),
            target.and_then(|victim| victim.position(host)),
        ) {
            let hit = if shot.bomb {
                (here[0] - at[0]).powi(2) + (here[2] - at[2]).powi(2)
                    <= BOMB_HIT_FLAT * BOMB_HIT_FLAT
                    && (here[1] - at[1]).abs() <= BOMB_HIT_UP
            } else {
                distance_sqr(here, at) <= SHOT_HIT * SHOT_HIT
            };
            if hit {
                let damage = if shot.bomb { BOMB_DAMAGE } else { SHOT_DAMAGE };
                let _ = victim.hurt(
                    host,
                    "minecraft:mob_projectile",
                    damage,
                    Some(entity),
                    owner_entity,
                );
                done = true;
            }
        }
    }
    if done {
        entity.discard(host);
        release(id);
        shot_drop(id);
    } else {
        shot_put(id, shot);
    }
}
