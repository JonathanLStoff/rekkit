use super::{close_bar, follow, leash_home, open_bar, stored_home, sync_bar, sync_viewers};
use mod_api::*;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use twilight_forust::boss::naga::{self as rules, Difficulty};

const INTIMIDATE: u32 = 15;
const WINDUP: u32 = 30;
const RUSH: u32 = 14;
const DAZE: u32 = 40;
const CRUMBLE: u32 = 20;
const HIT_SQR: f64 = 4.0;
const HIT_DAMAGE: f32 = 6.0;
const GRACE: u32 = 60;

pub const HEAD: &str = rules::HEAD;

#[derive(Clone, Copy)]
enum Phase {
    Wander,
    Intimidate(u32),
    Windup(u32),
    Rush([f64; 3], u32),
    Daze(u32),
    Crumble(u32),
}

#[derive(Clone)]
struct Head {
    phase: Phase,
    home: [f64; 3],
    segments: Vec<u32>,
    trail: VecDeque<[f64; 3]>,
    health: f32,
    quiet: u32,
    cooldown: u32,
    max: f32,
}

static HEADS: Mutex<Option<HashMap<u32, Head>>> = Mutex::new(None);
static OWNERS: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);
static OWED: Mutex<Option<HashMap<u32, f32>>> = Mutex::new(None);
static ORPHANS: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

pub(super) fn clear() {
    if let Ok(mut m) = HEADS.lock() {
        *m = None;
    }
    if let Ok(mut m) = OWNERS.lock() {
        *m = None;
    }
    if let Ok(mut m) = OWED.lock() {
        *m = None;
    }
    if let Ok(mut m) = ORPHANS.lock() {
        *m = None;
    }
}

fn take(id: u32) -> Option<Head> {
    HEADS
        .lock()
        .ok()?
        .get_or_insert_with(HashMap::new)
        .get(&id)
        .cloned()
}

fn put(id: u32, head: Head) {
    if let Ok(mut heads) = HEADS.lock() {
        heads.get_or_insert_with(HashMap::new).insert(id, head);
    }
}

fn forget(id: u32) {
    if let Ok(mut heads) = HEADS.lock() {
        heads.get_or_insert_with(HashMap::new).remove(&id);
    }
}

fn is_live(id: u32) -> bool {
    HEADS
        .lock()
        .ok()
        .and_then(|heads| heads.as_ref().map(|heads| heads.contains_key(&id)))
        .unwrap_or(false)
}

fn set_owner(segment: u32, head: u32) {
    if let Ok(mut owners) = OWNERS.lock() {
        owners
            .get_or_insert_with(HashMap::new)
            .insert(segment, head);
    }
}

fn owner(segment: u32) -> Option<u32> {
    OWNERS
        .lock()
        .ok()?
        .as_ref()
        .and_then(|owners| owners.get(&segment).copied())
}

fn forget_owner(segment: u32) {
    if let Ok(mut owners) = OWNERS.lock() {
        owners.get_or_insert_with(HashMap::new).remove(&segment);
    }
}

fn owe(head: u32, amount: f32) {
    if let Ok(mut owed) = OWED.lock() {
        *owed
            .get_or_insert_with(HashMap::new)
            .entry(head)
            .or_insert(0.0) += amount;
    }
}

fn take_owed(head: u32) -> f32 {
    OWED.lock()
        .ok()
        .and_then(|mut owed| owed.get_or_insert_with(HashMap::new).remove(&head))
        .unwrap_or(0.0)
}

fn difficulty(host: &mut dyn ServerHost, entity: EntityRef) -> Difficulty {
    match entity.level(host).and_then(|level| level.difficulty(host)) {
        Some("easy") => Difficulty::Easy,
        Some("hard") => Difficulty::Hard,
        _ => Difficulty::Normal,
    }
}

pub(super) fn spawn_head(
    host: &mut dyn ServerHost,
    id: u32,
    home: [f64; 3],
    difficulty: Difficulty,
) {
    let max = rules::max_health(difficulty);
    open_bar(host, id, "Naga", max);
    put(
        id,
        Head {
            phase: Phase::Wander,
            home,
            segments: Vec::new(),
            trail: VecDeque::new(),
            health: max,
            quiet: 0,
            cooldown: 0,
            max,
        },
    );
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(mut head) = take(id) else {
        if let Some((entity, here)) = host
            .entity(id)
            .and_then(|entity| Some((entity, entity.position(host)?)))
        {
            let difficulty = difficulty(host, entity);
            let home = stored_home(host, entity, here);
            spawn_head(host, id, home, difficulty);
        }
        return;
    };
    let Some(entity) = host.entity(id) else {
        for segment in head.segments.drain(..) {
            forget_owner(segment);
            if let Some(part) = host.entity(segment) {
                part.discard(host);
            }
        }
        close_bar(host, id);
        forget(id);
        take_owed(id);
        return;
    };
    let (Some(here), Some(mob)) = (entity.position(host), host.mob(entity)) else {
        put(id, head);
        return;
    };
    let living = host.living(entity);
    let mut health = living
        .and_then(|living| living.health(host))
        .unwrap_or(head.health);
    let owed = take_owed(id);
    if owed > 0.0 {
        health = (health - owed).max(0.0);
        if let Some(living) = living {
            living.set_health(host, health);
        }
    }
    if health < head.health {
        head.quiet = 0;
    } else {
        head.quiet += 1;
    }
    let regen = head.quiet >= rules::REGEN_QUIET
        && (head.quiet - rules::REGEN_QUIET).is_multiple_of(rules::REGEN_PERIOD)
        && health < head.max;
    if let (true, Some(living)) = (regen, living) {
        living.set_health(host, health + 1.0);
    }
    head.health = health;
    sync_bar(host, id, health);
    if let Some(level) = entity.level(host) {
        sync_viewers(host, id, level, here);
    }

    head.trail.push_front(here);
    head.trail
        .truncate((rules::MAX_SEGMENTS as usize + 1) * rules::TRAIL_STEP);

    let wanted = rules::segments_for(health, head.max) as usize;
    while head.segments.len() < wanted {
        let Some(part) = host.summon(
            entity
                .level(host)
                .map(|l| l.dimension_id())
                .unwrap_or_default(),
            &format!("{}{}", super::super::creature::PREFIX, rules::SEGMENT),
            here,
            Compound::default(),
        ) else {
            break;
        };
        set_owner(part, id);
        head.segments.push(part);
    }
    while head.segments.len() > wanted {
        if let Some(part) = head.segments.pop() {
            forget_owner(part);
            if let Some(part) = host.entity(part) {
                part.discard(host);
            }
        }
    }
    for (index, segment) in head.segments.iter().enumerate() {
        if let (Some(part), Some(at)) = (
            host.entity(*segment),
            follow(&head.trail, index, rules::TRAIL_STEP),
        ) {
            part.teleport_to(host, at, None);
        }
    }

    if leash_home(host, entity, head.home, here, rules::LEASH) {
        head.phase = Phase::Wander;
    }
    let target = mob.target(host).map(LivingRef::entity);
    let Some(target) = target else {
        head.phase = Phase::Wander;
        put(id, head);
        return;
    };
    let Some(them) = target.position(host) else {
        put(id, head);
        return;
    };
    let offset = [them[0] - here[0], them[1] - here[1], them[2] - here[2]];
    let flat = offset[0] * offset[0] + offset[2] * offset[2];
    head.cooldown = head.cooldown.saturating_sub(1);

    if flat <= HIT_SQR && head.cooldown == 0 && !matches!(head.phase, Phase::Rush(..)) {
        let _ = target.hurt(
            host,
            "minecraft:mob_attack",
            HIT_DAMAGE,
            Some(entity),
            Some(entity),
        );
        head.cooldown = rules::ATTACK_COOLDOWN;
    }

    head.phase = match head.phase {
        Phase::Wander => Phase::Intimidate(INTIMIDATE),
        Phase::Intimidate(left) if left > 1 => {
            mob.stop(host);
            Phase::Intimidate(left - 1)
        }
        Phase::Intimidate(_) if offset[1] > 1.0 => Phase::Crumble(CRUMBLE),
        Phase::Intimidate(_) => Phase::Windup(WINDUP),
        Phase::Windup(left) if left > 1 => {
            entity.set_velocity(host, [0.0; 3]);
            Phase::Windup(left - 1)
        }
        Phase::Windup(_) => {
            let length = (flat + offset[1] * offset[1]).sqrt().max(1e-6);
            let speed = rules::body_speed(head.segments.len() as u32) * 6.0;
            Phase::Rush(offset.map(|v| v / length * speed), RUSH)
        }
        Phase::Rush(direction, left) if left > 0 && flat > HIT_SQR => {
            entity.set_velocity(host, direction);
            Phase::Rush(direction, left - 1)
        }
        Phase::Rush(..) if flat <= HIT_SQR => {
            let _ = target.hurt(
                host,
                "minecraft:mob_attack",
                HIT_DAMAGE,
                Some(entity),
                Some(entity),
            );
            Phase::Intimidate(INTIMIDATE)
        }
        Phase::Rush(..) => Phase::Daze(DAZE),
        Phase::Daze(left) if left > 1 => {
            mob.stop(host);
            Phase::Daze(left - 1)
        }
        Phase::Daze(_) => Phase::Intimidate(INTIMIDATE),
        Phase::Crumble(left) if left > 1 => {
            crumble(
                host,
                entity,
                them,
                here[1],
                head.trail.len() as u32 + head.quiet,
            );
            Phase::Crumble(left - 1)
        }
        Phase::Crumble(_) => Phase::Windup(WINDUP),
    };
    put(id, head);
}

fn orphan_ticks(segment: u32) -> u32 {
    ORPHANS.lock().ok().map_or(u32::MAX, |mut orphans| {
        let ticks = orphans
            .get_or_insert_with(HashMap::new)
            .entry(segment)
            .or_insert(0);
        *ticks += 1;
        *ticks
    })
}

fn forget_orphan(segment: u32) {
    if let Ok(mut orphans) = ORPHANS.lock() {
        orphans.get_or_insert_with(HashMap::new).remove(&segment);
    }
}

pub fn segment_tick(host: &mut dyn ServerHost, id: u32) {
    let attached = owner(id).is_some_and(|head| is_live(head) && host.entity(head).is_some());
    if attached {
        return;
    }
    if orphan_ticks(id) < GRACE {
        return;
    }
    forget_owner(id);
    forget_orphan(id);
    if let Some(part) = host.entity(id) {
        part.discard(host);
    }
}

pub(super) fn segment_hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    let Some(head) = owner(event.entity as u32) else {
        return;
    };
    let damage = event.container.new_damage();
    owe(head, (damage * 2.0 / 3.0).round());
    event.container.set_new_damage(0.0);
}

fn crumble(host: &mut dyn ServerHost, entity: EntityRef, feet: [f64; 3], naga_y: f64, roll: u32) {
    if feet[1] <= naga_y {
        return;
    }
    let Some(level) = entity.level(host) else {
        return;
    };
    let pos = [
        feet[0].floor() as i32 + (roll % 5) as i32 - 2,
        feet[1].floor() as i32 - 1,
        feet[2].floor() as i32 + ((roll / 5) % 5) as i32 - 2,
    ];
    let air = host
        .block_key("minecraft:air")
        .and_then(|key| host.block_state_default(key));
    if let Some(air) = air {
        let _ = level.set_block(
            host,
            pos,
            air,
            BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
        );
    }
}
