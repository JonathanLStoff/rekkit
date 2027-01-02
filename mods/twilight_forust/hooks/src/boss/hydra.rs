use super::{close_bar, distance_sqr, leash_home, open_bar, sync_bar, sync_viewers};
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const HEAD: &str = "hydra";
pub const SPAWN_RANGE: f64 = 50.0;
const KIND: &str = "twilight_forust:hydra";
const HEAD_KIND: &str = "twilight_forust:hydra_head";
const MORTAR: &str = "twilight_forust:hydra_mortar";
const NAME: &str = "Hydra";
const MAX_HEALTH: f32 = 360.0;
const HEAD_MAX: f32 = 120.0;
const SEVEN: usize = 7;
const FRONT: usize = 3;
const LEASH: [f64; 3] = [24.0, 12.0, 24.0];
const HEAL_QUIET: u32 = 1000;
const HEAL_PERIOD: u32 = 5;
const ARMOUR: f32 = 8.0;
const RESPAWN: u32 = 100;
const DYING: u32 = 11;
const DEATH_TICKS: u32 = 200;
const HEAD_DEATH_PERIOD: u32 = 20;
const HEAD_DEATH_LAST: u32 = 140;
const DEATH_SOUND: &str = "minecraft:entity.wither.death";
const HEAD_SOUND: &str = "minecraft:entity.generic.explode";
const DEAD: u32 = 12;
const BITE_DAMAGE: f32 = 48.0;
const FLAME_DAMAGE: f32 = 19.0;
const MORTAR_DAMAGE: f32 = 18.0;
const MORTAR_LIFE: u32 = 80;
const MORTAR_HIT: f64 = 1.0;
const MORTAR_SPEED: f64 = 0.9;
const BITE_REACH: f64 = 3.0;
const SAVE_PERIOD: u32 = 20;
const NECK: [[f64; 3]; SEVEN] = [
    [0.0, 3.5, -3.0],
    [-2.5, 3.0, -2.5],
    [2.5, 3.0, -2.5],
    [-3.5, 2.5, 0.0],
    [3.5, 2.5, 0.0],
    [-3.0, 2.5, 3.0],
    [3.0, 2.5, 3.0],
];
const TIMINGS: [(u32, u32); 17] = [
    (10, 0),
    (40, 2),
    (80, 3),
    (7, 4),
    (40, 13),
    (40, 6),
    (100, 7),
    (30, 13),
    (40, 9),
    (25, 10),
    (30, 13),
    (70, 12),
    (20, 12),
    (80, 0),
    (20, 15),
    (10, 16),
    (50, 0),
];

#[derive(Clone)]
struct Head {
    hid: u32,
    body: u32,
    index: usize,
    state: u32,
    timer: u32,
    damage: f32,
    respawn: Option<u32>,
}

#[derive(Clone)]
struct Body {
    home: [f64; 3],
    heads: Vec<u32>,
    owed: f32,
    quiet: u32,
    tick: u32,
    dead: bool,
    dying: u32,
}

struct State {
    bodies: BTreeMap<u32, Body>,
    heads: BTreeMap<u32, Head>,
    mortars: BTreeMap<u32, (u32, u32)>,
}

static STATE: Mutex<State> = Mutex::new(State {
    bodies: BTreeMap::new(),
    heads: BTreeMap::new(),
    mortars: BTreeMap::new(),
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn clear() {
    let mut s = lock();
    s.bodies.clear();
    s.heads.clear();
    s.mortars.clear();
}

enum Act {
    Bite,
    Flame,
    Mortar([f64; 3]),
}

fn roll(seed: u32, n: u32) -> u32 {
    seed.wrapping_mul(2_654_435_761).rotate_left(11) % n
}

fn mouth_open(state: u32) -> bool {
    matches!(state, 2 | 5 | 6 | 8 | 9 | 16)
}

fn head_at(here: [f64; 3], index: usize) -> [f64; 3] {
    let offset = NECK[index];
    [
        here[0] + offset[0],
        here[1] + offset[1],
        here[2] + offset[2],
    ]
}

fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

fn target_of(host: &mut dyn ServerHost, entity: EntityRef) -> Option<(EntityRef, [f64; 3])> {
    let victim = host
        .mob(entity)
        .and_then(|mob| mob.target(host))
        .map(LivingRef::entity)?;
    let at = victim.position(host)?;
    Some((victim, at))
}

fn dimension(host: &mut dyn ServerHost, entity: EntityRef) -> &'static str {
    entity
        .level(host)
        .map(|level| level.dimension_id())
        .unwrap_or_default()
}

fn pick(
    head: &Head,
    seed: u32,
    target: [f64; 3],
    pos: [f64; 3],
    biting: bool,
    alive: usize,
) -> Option<u32> {
    let dist = distance_sqr(pos, target).sqrt();
    if head.index < FRONT
        && (4.0..=10.0).contains(&dist)
        && alive > 2
        && !biting
        && roll(seed, 10) == 0
    {
        return Some(1);
    }
    if dist <= 20.0 && roll(seed, 100) == 0 {
        return Some(5);
    }
    if (8.0..=32.0).contains(&dist) && target[1] <= pos[1] && roll(seed, 160) == 0 {
        return Some(8);
    }
    None
}

fn step(
    head: &mut Head,
    seed: u32,
    target: Option<[f64; 3]>,
    pos: [f64; 3],
    biting: bool,
    alive: usize,
) -> Option<Act> {
    if head.state == DEAD {
        if let Some(left) = head.respawn {
            if left <= 1 {
                head.state = 14;
                head.timer = TIMINGS[14].0;
                head.respawn = None;
            } else {
                head.respawn = Some(left - 1);
            }
        }
        return None;
    }
    head.timer = head.timer.saturating_sub(1);
    if head.timer == 0 {
        if head.state == 0 {
            match target.and_then(|at| pick(head, seed, at, pos, biting, alive)) {
                Some(next) => {
                    head.state = next;
                    head.timer = TIMINGS[next as usize].0;
                }
                None => head.timer = TIMINGS[0].0,
            }
        } else if head.state == DYING {
            head.state = DEAD;
        } else {
            let next = TIMINGS[head.state as usize].1;
            head.state = next;
            head.timer = TIMINGS[next as usize].0;
        }
    }
    match head.state {
        3 if head.timer == TIMINGS[3].0 => Some(Act::Bite),
        6 if head.timer.is_multiple_of(5) => Some(Act::Flame),
        9 if head.timer.is_multiple_of(10) => target.map(Act::Mortar),
        _ => None,
    }
}

fn spawn_head(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    here: [f64; 3],
    index: usize,
) -> Option<u32> {
    let dim = dimension(host, entity);
    host.summon(dim, HEAD_KIND, head_at(here, index), Compound::default())
}

fn adopt(host: &mut dyn ServerHost, id: u32, entity: EntityRef, here: [f64; 3]) {
    let nbt = entity.nbt(host).unwrap_or_default();
    let fresh = int(&nbt, "HeadsActive").is_none();
    let axis = |key: &str| int(&nbt, key).map_or(here[0], f64::from);
    let home = if fresh {
        here
    } else {
        [
            axis("HomeX"),
            int(&nbt, "HomeY").map_or(here[1], f64::from),
            int(&nbt, "HomeZ").map_or(here[2], f64::from),
        ]
    };
    let active = if fresh {
        FRONT
    } else {
        int(&nbt, "HeadsActive").unwrap_or(0).clamp(0, SEVEN as i32) as usize
    };
    if let (true, Some(living)) = (fresh, host.living(entity)) {
        living.set_health(host, MAX_HEALTH);
    }
    let mut heads = Vec::new();
    for index in 0..SEVEN {
        let Some(hid) = spawn_head(host, entity, here, index) else {
            continue;
        };
        let alive = index < active;
        let head = Head {
            hid,
            body: id,
            index,
            state: if alive { 0 } else { DEAD },
            timer: if alive { 60 } else { 0 },
            damage: 0.0,
            respawn: if alive || index >= active + 2 {
                None
            } else {
                Some(RESPAWN)
            },
        };
        heads.push(hid);
        lock().heads.insert(hid, head);
    }
    lock().bodies.insert(
        id,
        Body {
            home,
            heads,
            owed: 0.0,
            quiet: 0,
            tick: 0,
            dead: false,
            dying: int(&nbt, "Dying").unwrap_or(0).max(0) as u32,
        },
    );
}

fn dying_tick(host: &mut dyn ServerHost, id: u32, entity: EntityRef, here: [f64; 3]) {
    let next = {
        let mut s = lock();
        let Some(body) = s.bodies.get_mut(&id) else {
            return;
        };
        body.dying += 1;
        body.dying
    };
    if let Some(living) = host.living(entity) {
        living.set_health(host, 1.0);
    }
    if next == 1 {
        play(host, here, DEATH_SOUND, 2.0);
        let mut s = lock();
        for head in s.heads.values_mut().filter(|head| head.body == id) {
            head.respawn = None;
        }
    }
    if next % HEAD_DEATH_PERIOD == 0 && next <= HEAD_DEATH_LAST {
        let index = (next / HEAD_DEATH_PERIOD - 1) as usize;
        let mut killed = None;
        {
            let mut s = lock();
            if let Some(head) = s
                .heads
                .values_mut()
                .find(|head| head.body == id && head.index == index)
                .filter(|head| head.state != DYING && head.state != DEAD)
            {
                head.state = DYING;
                head.timer = TIMINGS[11].0;
                killed = Some(head_at(here, index));
            }
        }
        if let Some(at) = killed {
            play(host, at, HEAD_SOUND, 1.0);
        }
    }
    if next >= DEATH_TICKS {
        die(host, id, entity);
        return;
    }
    let mut nbt = Compound::default();
    nbt.insert("Dying".into(), Tag::Int(next as i32));
    entity.merge_nbt(host, nbt);
}

fn play(host: &mut dyn ServerHost, at: [f64; 3], sound: &str, volume: f32) {
    if let Some(mut game) = Game::new(host) {
        game.play_sound(sound, at, volume, 1.0);
    }
}

fn look(from: [f64; 3], to: [f64; 3]) -> (f32, f32) {
    let (dx, dy, dz) = (to[0] - from[0], to[1] - from[1], to[2] - from[2]);
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = (-dy).atan2(dx.hypot(dz)).to_degrees() as f32;
    (yaw, pitch)
}

fn cleanup(host: &mut dyn ServerHost, id: u32) {
    close_bar(host, id);
    cleanup_parts(host, id);
    lock().bodies.remove(&id);
}

fn die(host: &mut dyn ServerHost, id: u32, entity: EntityRef) {
    close_bar(host, id);
    cleanup_parts(host, id);
    if let Some(body) = lock().bodies.get_mut(&id) {
        body.dead = true;
        body.heads.clear();
    }
    if let Some(living) = host.living(entity) {
        living.set_health(host, 0.0);
    }
}

fn cleanup_parts(host: &mut dyn ServerHost, id: u32) {
    let (heads, mortars) = {
        let mut s = lock();
        let heads: Vec<u32> = s
            .heads
            .iter()
            .filter(|(_, head)| head.body == id)
            .map(|(hid, _)| *hid)
            .collect();
        for hid in &heads {
            s.heads.remove(hid);
        }
        let mortars: Vec<u32> = s
            .mortars
            .iter()
            .filter(|(_, (owner, _))| *owner == id)
            .map(|(shot, _)| *shot)
            .collect();
        for shot in &mortars {
            s.mortars.remove(shot);
        }
        (heads, mortars)
    };
    for part in heads.into_iter().chain(mortars) {
        if let Some(entity) = host.entity(part) {
            entity.discard(host);
        }
    }
}

fn fire_mortar(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    body: u32,
    from: [f64; 3],
    to: [f64; 3],
) {
    let offset = [to[0] - from[0], to[1] - from[1] + 1.0, to[2] - from[2]];
    let length = offset.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-6);
    let velocity = offset.map(|c| c / length * MORTAR_SPEED);
    let dim = dimension(host, entity);
    if let Some(shot) = host.summon(dim, MORTAR, from, Compound::default()) {
        lock().mortars.insert(shot, (body, 0));
        if let Some(part) = host.entity(shot) {
            part.set_velocity(host, velocity);
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        cleanup(host, id);
        return;
    };
    let Some(here) = entity.position(host) else {
        return;
    };
    if !lock().bodies.contains_key(&id) {
        adopt(host, id, entity, here);
    }
    let body = {
        let mut s = lock();
        let Some(body) = s.bodies.get_mut(&id) else {
            return;
        };
        if body.dead {
            return;
        }
        body.tick = body.tick.wrapping_add(1);
        body.quiet = body.quiet.saturating_add(1);
        body.clone()
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    let owed = lock_owed(id);
    let mut health = living.health(host).unwrap_or(MAX_HEALTH) - owed;
    if body.quiet > HEAL_QUIET && body.quiet % HEAL_PERIOD == 0 {
        health = (health + 1.0).min(MAX_HEALTH);
    }
    if health <= 0.0 || body.dying > 0 {
        dying_tick(host, id, entity, here);
        return;
    }
    living.set_health(host, health);
    let found = target_of(host, entity);
    let target = found.map(|(_, at)| at);
    let victim = found.map(|(victim, _)| victim);
    let mut heads: Vec<Head> = Vec::new();
    let mut kept = Vec::new();
    for hid in &body.heads {
        if host.entity(*hid).is_none() {
            lock().heads.remove(hid);
            continue;
        }
        if let Some(head) = lock().heads.get(hid).cloned() {
            kept.push(*hid);
            heads.push(head);
        }
    }
    let biting = heads.iter().any(|head| (1..=3).contains(&head.state));
    let alive = heads
        .iter()
        .filter(|head| head.state != DYING && head.state != DEAD)
        .count();
    let mut actions: Vec<(usize, Act)> = Vec::new();
    let mut died = false;
    for head in &mut heads {
        if head.damage >= HEAD_MAX && head.state != DYING && head.state != DEAD {
            head.state = DYING;
            head.timer = TIMINGS[11].0;
            head.damage = 0.0;
            head.respawn = Some(RESPAWN);
            died = true;
        }
        let seed = body.tick.wrapping_add(head.index as u32 * 7919);
        let pos = head_at(here, head.index);
        if let Some(act) = step(head, seed, target, pos, biting, alive) {
            actions.push((head.index, act));
        }
    }
    if let (true, Some(spare)) = (
        died,
        heads
            .iter_mut()
            .find(|head| head.state == DEAD && head.respawn.is_none()),
    ) {
        spare.respawn = Some(RESPAWN);
    }
    let alive_now = heads
        .iter()
        .filter(|head| head.state != DYING && head.state != DEAD)
        .count();
    {
        let mut s = lock();
        for head in &heads {
            s.heads.insert(head.hid, head.clone());
        }
        if let Some(stored) = s.bodies.get_mut(&id) {
            stored.heads = kept;
        }
    }
    for head in &heads {
        if let Some(part) = host.entity(head.hid) {
            let at = head_at(here, head.index);
            part.teleport_to(host, at, None);
            if let Some(to) = target {
                let (yaw, pitch) = look(at, to);
                part.set_rotation(host, yaw, pitch);
            }
        }
    }
    for (index, act) in actions {
        let at = head_at(here, index);
        match (act, victim, target) {
            (Act::Bite, Some(victim), Some(to))
                if distance_sqr(at, to) <= BITE_REACH * BITE_REACH =>
            {
                let _ = victim.hurt(
                    host,
                    "minecraft:mob_attack",
                    BITE_DAMAGE,
                    Some(entity),
                    Some(entity),
                );
            }
            (Act::Flame, Some(victim), Some(to)) if distance_sqr(at, to) <= 400.0 => {
                let _ = victim.hurt(
                    host,
                    "minecraft:mob_projectile",
                    FLAME_DAMAGE,
                    Some(entity),
                    Some(entity),
                );
            }
            (Act::Mortar(to), _, _) => fire_mortar(host, entity, id, at, to),
            _ => {}
        }
    }
    open_bar(host, id, NAME, MAX_HEALTH);
    sync_bar(host, id, health);
    if let Some(level) = entity.level(host) {
        sync_viewers(host, id, level, here);
    }
    leash_home(host, entity, body.home, here, LEASH);
    if body.tick % SAVE_PERIOD == 0 {
        let mut nbt = Compound::default();
        nbt.insert("HeadsActive".into(), Tag::Int(alive_now as i32));
        nbt.insert("HomeX".into(), Tag::Int(body.home[0].round() as i32));
        nbt.insert("HomeY".into(), Tag::Int(body.home[1].round() as i32));
        nbt.insert("HomeZ".into(), Tag::Int(body.home[2].round() as i32));
        entity.merge_nbt(host, nbt);
    }
}

fn lock_owed(id: u32) -> f32 {
    let mut s = lock();
    s.bodies
        .get_mut(&id)
        .map(|body| std::mem::take(&mut body.owed))
        .unwrap_or(0.0)
}

pub fn head_tick(host: &mut dyn ServerHost, id: u32) {
    let known = {
        let s = lock();
        s.heads
            .get(&id)
            .is_some_and(|head| s.bodies.contains_key(&head.body))
    };
    if !known {
        lock().heads.remove(&id);
        if let Some(part) = host.entity(id) {
            part.discard(host);
        }
    }
}

pub fn mortar_tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        lock().mortars.remove(&id);
        return;
    };
    let Some((body, age)) = lock().mortars.get(&id).copied() else {
        entity.discard(host);
        return;
    };
    let Some(body_entity) = host.entity(body) else {
        lock().mortars.remove(&id);
        entity.discard(host);
        return;
    };
    lock().mortars.insert(id, (body, age + 1));
    let Some(at) = entity.position(host) else {
        return;
    };
    let hit = target_of(host, body_entity)
        .filter(|(_, to)| distance_sqr(at, *to) <= MORTAR_HIT * MORTAR_HIT);
    let mut mega = false;
    if let Some((victim, _)) = hit {
        let _ = victim.hurt(
            host,
            "minecraft:mob_projectile",
            MORTAR_DAMAGE,
            Some(entity),
            Some(body_entity),
        );
        mega = !host
            .living(body_entity)
            .and_then(|living| living.has_line_of_sight(host, victim))
            .unwrap_or(true);
    }
    if hit.is_some() || age >= MORTAR_LIFE {
        burst(host, entity, body_entity, at, mega);
        lock().mortars.remove(&id);
        entity.discard(host);
    }
}

fn burst(host: &mut dyn ServerHost, shot: EntityRef, source: EntityRef, at: [f64; 3], mega: bool) {
    let Some(level) = shot.level(host) else {
        return;
    };
    let (power, interaction) = if mega {
        (4.0, ExplosionInteraction::Mob)
    } else {
        (0.1, ExplosionInteraction::None)
    };
    let _ = level.explode(
        host,
        Some(source),
        at,
        power,
        false,
        interaction,
        ExplosionSettings::default(),
    );
}

pub(super) fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    let victim = event.entity as u32;
    if event.kind == KIND {
        event.container.set_new_damage(0.0);
        return;
    }
    if event.kind != HEAD_KIND {
        return;
    }
    let raw = event.container.new_damage();
    event.container.set_new_damage(0.0);
    let mut s = lock();
    let Some(head) = s.heads.get_mut(&victim) else {
        return;
    };
    if head.state == DYING || head.state == DEAD {
        return;
    }
    let dealt = if mouth_open(head.state) {
        raw
    } else {
        (raw / ARMOUR).round()
    };
    head.damage += dealt;
    let body = head.body;
    if let Some(stored) = s.bodies.get_mut(&body) {
        stored.owed += dealt;
        stored.quiet = 0;
    }
}
