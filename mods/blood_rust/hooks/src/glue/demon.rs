use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use blood_rust::demon::elementals::{
    self, CRY, Flight, RANGE as SEARCH, RETORT, SEARCH_EVERY, charge,
};
use blood_rust::demon::mobs_a::{self, BRAWL, BRAWL_SPEED, CALL, FIREBALL, FREEZE, PUNCH};
use blood_rust::demon::stats::{DEMONS, Demon, Hit, Melee, Ranged, meat};
use blood_rust::spell::impact::simple_shot::Shot;
use blood_rust::spell::paradigm::Caster;
use blood_rust::spell::simple::Throw;
use blood_rust::world::{Act, View as _};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::seen;

use super::demon_placer::{self, Kept, keep, kept, owner_of};
use super::{acts, projectile};

pub(super) const PREFIX: &str = "blood_rust:minor_demon_grunt";

const RANGE: f64 = 15.0;

const FOLLOW_FAR: f64 = 10.0;

const RECALL_FAR: f64 = 12.0;
const FOLLOW_EVERY: i32 = 10;
const CALL_TICKS: i32 = 600;
const CALL_NEAR: f64 = 3.0;
const REINFORCEMENTS: &str = "minecraft:spawn_reinforcements";

const TAMER: &str = "blood_rust:weak_blood_orb";

struct Seen {
    kinds: Vec<(EntityTypeKey, &'static Demon)>,

    marked: Option<HashMap<u32, Mark>>,
    hunger: Option<EffectKey>,
}

type Mark = (&'static Demon, bool);

static SEEN: Mutex<Seen> = Mutex::new(Seen {
    kinds: Vec::new(),
    marked: None,
    hunger: None,
});

static FLIGHTS: Mutex<Option<HashMap<u32, Flight>>> = Mutex::new(None);

const STEADY_SIGHT: i32 = 19;

type Aim = (i32, Option<i32>);

static NEXT_SHOT: Mutex<Option<HashMap<u32, Aim>>> = Mutex::new(None);

type Call = ([f64; 3], i32);

static CALLED: Mutex<Option<HashMap<u32, Call>>> = Mutex::new(None);

static AGGRO: Mutex<Vec<u32>> = Mutex::new(Vec::new());

static STRUCK: Mutex<Vec<u32>> = Mutex::new(Vec::new());

static DEFENDING: AtomicBool = AtomicBool::new(false);

fn row(kind: &str) -> Option<&'static Demon> {
    let name = kind.strip_prefix("blood_rust:")?;
    DEMONS.iter().find(|demon| demon.name == name)
}

pub fn register(r: &mut dyn Registrar) {
    for demon in DEMONS {
        let damage = match demon.melee {
            Melee::Fixed { untamed, .. } => untamed,

            Melee::Roll { base, spread } => base + (spread / 2) as f32,
        };

        let speed = demon.speed.to_string().parse().unwrap_or(0.3);

        let elemental = demon.name.ends_with("_elemental");
        let attributes = vec![
            ("minecraft:max_health".into(), f64::from(demon.health[0])),
            ("minecraft:movement_speed".into(), speed),
            ("minecraft:attack_damage".into(), f64::from(damage)),
            ("minecraft:armor".into(), if elemental { 10.0 } else { 0.0 }),
            ("minecraft:follow_range".into(), 16.0),
            (REINFORCEMENTS.into(), 0.0),
        ];
        if let Err(error) = r.declare_entity_attributes(demon.name, "minecraft:husk", attributes) {
            log::error!("blood_rust:{}: {error:?}", demon.name);
        }
    }
}

pub fn join(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    let Some(kind) = event
        .kind
        .strip_prefix("blood_rust:")
        .and_then(mobs_a::named)
    else {
        return;
    };
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(mob), Some(living)) = (host.mob(entity), host.living(entity)) else {
        return;
    };
    for goal in mob.goals(host).unwrap_or_default() {
        mob.remove_goal(host, goal.id);
    }
    for goal in mob.target_goals(host).unwrap_or_default() {
        mob.remove_target_goal(host, goal.id);
    }

    mob.set_baby(host, false);
    living.set_attribute_base(host, REINFORCEMENTS, 0.0);
    if kind.name == mobs_a::ELEMENTAL.name {
        entity.set_no_gravity(host, true);
        return;
    }
    if kind.name != "ice_demon" {
        mob.set_pathfinding_malus(host, PathType::Water, -1.0);
    }

    let mut goals = vec![
        (1, GoalSpec::Float),
        (
            5,
            GoalSpec::Stroll {
                speed: 1.0,
                interval: 120,
                water_avoiding: None,
                swim: false,
                flying: false,
            },
        ),
        (
            6,
            GoalSpec::LookAtPlayer {
                range: 8.0,
                probability: 0.02,
                only_horizontal: false,
                mobs: false,
                only: None,
            },
        ),
        (7, GoalSpec::RandomLookAround),
    ];
    if let Some(yd) = kind.leaps {
        goals.push((2, GoalSpec::LeapAtTarget { yd }));
    }
    if kind.shoots.is_none() {
        goals.push((
            3,
            GoalSpec::MeleeAttack {
                speed: 1.0,
                follow_unseen: true,
            },
        ));
    }
    let mut added = goals
        .iter()
        .all(|(priority, goal)| mob.add_goal(host, *priority, goal));
    added &= mob.add_target_goal(host, 3, &GoalSpec::HurtByTarget { alert: true });
    if kind.hunts_players {
        let players = GoalSpec::NearestTarget {
            prey: MobFilter::Player,
            must_see: false,
            must_reach: false,
            interval: 10,
        };
        added &= mob.add_target_goal(host, 4, &players);
    }
    if !added {
        log::error!("{}: the game refused one of its goals", event.kind);
    }
}

pub fn experience(host: &mut dyn ServerHost, event: &mut LivingExperienceDropEvent<'_>) {
    let own = event
        .kind
        .strip_prefix("blood_rust:")
        .and_then(mobs_a::named);
    if own.is_none() || event.amount == 0 {
        return;
    }
    if let Some(level) = host.entity(event.entity).and_then(|own| own.level(host)) {
        event.amount = 1 + mobs_a::roll(acts::view(host, level).random(), 3) as i32;
    }
}

pub fn voice(host: &mut dyn ServerHost, event: &mut PlayLevelSoundAtPositionEvent<'_>) -> Flow {
    let sound = event.sound.to_string();
    let Some(what) = sound.strip_prefix("minecraft:entity.husk.") else {
        return Flow::Continue;
    };
    let at = event.position;
    let far = |to: [f64; 3]| (0..3).map(|a| (to[a] - at[a]).powi(2)).sum::<f64>();

    let nearest = event
        .level
        .entities_in(host, at.map(|v| v - 2.0), at.map(|v| v + 2.0))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|other| {
            let kind = other.kind(host)?.id(host);
            let husk = kind == "minecraft:husk" || row(&kind).is_some();
            husk.then_some((far(other.position(host)?), kind, other))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((mob, body)) = nearest.and_then(|(_, kind, body)| {
        Some((mobs_a::named(kind.strip_prefix("blood_rust:")?)?, body))
    }) else {
        return Flow::Continue;
    };
    let (name, volume, pitch) = match what {
        "ambient" if mob.name == "boulder_fist" => {
            let owned = owner_of(host, body).is_some();
            let hunting = !owned && host.mob(body).is_some_and(|mob| mob.target(host).is_some());
            let health = host.living(body).and_then(|living| living.health(host));
            let weak = health.is_some_and(|health| health < 10.0) && owned;

            let third = event.pitch.to_bits().is_multiple_of(3);
            let name = mobs_a::wolfish(hunting, weak, third);
            (Some(name.to_owned()), mob.volume, event.pitch)
        }
        "ambient" => (mob.ambient.map(str::to_owned), mob.volume, event.pitch),
        "hurt" => (mob.hurt.map(str::to_owned), mob.volume, event.pitch),
        "death" => (mob.death.map(str::to_owned), mob.volume, event.pitch),
        "step" if mob.name == mobs_a::ELEMENTAL.name => {
            (Some("minecraft:entity.zombie.step".to_owned()), 0.15, 1.0)
        }
        "step" => {
            let below = [at[0], at[1] - 0.2, at[2]].map(|v| v.floor() as i32);
            let ground = event
                .level
                .block_state(host, below)
                .and_then(|state| host.block_states().sound(state));
            match ground {
                Some(ground) => (
                    Some(ground.step.to_string()),
                    ground.volume * 0.15,
                    ground.pitch,
                ),
                None => (None, 0.0, 1.0),
            }
        }
        _ => return Flow::Continue,
    };
    let Some(name) = name.and_then(|name| Identifier::parse(&name).ok()) else {
        return Flow::Cancel;
    };
    *event.sound = name;
    event.volume = volume;
    event.pitch = pitch;
    Flow::Continue
}

pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let demon = row(event.kind).filter(|demon| demon.tameable())?;
    if event.hand != Hand::Main {
        return None;
    }
    let id = event.entity as u32;
    let host = match host {
        HostSide::Server(host) => host,

        HostSide::Client(host) => {
            let me = host.local_player()?.uuid();
            let item = event
                .stack
                .map(|stack| seen(&*host, stack).item)
                .unwrap_or_default();
            let answers = match kept(host, id).owner {
                None => item == TAMER,
                Some((owner, _)) => owner == me || meat(&item).is_some(),
            };
            return answers.then_some(InteractionResult::Success);
        }
    };
    let entity = host.entity(id)?;
    let (mob, living) = (host.mob(entity)?, host.living(entity)?);
    let player = host.acting_player()?;
    let me = player.uuid();
    let old = kept(host, id);
    let item = event
        .stack
        .map(|stack| Game::new(&mut *host).map(|game| game.item_id(stack.item())));
    let item = item.flatten().unwrap_or_default();
    let Some((owner, _)) = &old.owner else {
        if item != TAMER || mob.target(host).is_some() {
            return None;
        }
        let name = player.name(&*host).unwrap_or_default();
        if !Game::new(&mut *host)?
            .with_player(me, event.stack)
            .consume_held()
        {
            return None;
        }
        demon_placer::tame(host, entity, demon, (me, name), true);
        living.set_health(host, demon.health[1]);
        mob.stop(host);
        hearts(host, me, entity, demon);
        return Some(InteractionResult::Success);
    };
    let owner = *owner;
    if let Some(points) = meat(&item)
        && living.health(host)? < living.max_health(host)?
    {
        if !Game::new(&mut *host)?
            .with_player(me, event.stack)
            .consume_held()
        {
            return None;
        }
        living.heal(host, points);
        return Some(InteractionResult::Success);
    }
    if owner != me {
        return None;
    }
    let sitting = !old.sitting;
    keep(host, id, Kept { sitting, ..old });
    mob.set_target(host, None);
    mob.stop(host);
    let line = if sitting {
        "message.blood_rust.demon_stays"
    } else {
        "message.blood_rust.demon_follows"
    };
    let _ = player.tell(host, Text::translate(line, Vec::new()));
    Some(InteractionResult::Success)
}

fn hearts(host: &mut dyn ServerHost, player: u128, entity: EntityRef, demon: &Demon) {
    let Some([x, y, z]) = entity.position(host) else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(player, None)) else {
        return;
    };
    for i in 0..7 {
        let angle = f64::from(i) * std::f64::consts::TAU / 7.0;
        let wide = f64::from(demon.width);
        let up = 0.5 + f64::from(demon.height) * f64::from(i % 3) / 2.0;
        let at = [x + angle.cos() * wide, y + up, z + angle.sin() * wide];
        acts::particles(&mut game, "heart", at, [0.0, 0.02, 0.0]);
    }
}

fn sits(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let struck = STRUCK.lock().is_ok_and(|mut struck| {
        let before = struck.len();
        struck.retain(|id| *id != entity.id());
        struck.len() != before
    });
    let old = kept(host, entity.id());
    if !old.sitting {
        return false;
    }
    if struck {
        let up = Kept {
            sitting: false,
            ..old
        };
        keep(host, entity.id(), up);
        return false;
    }
    if let Some(mob) = host.mob(entity) {
        if mob.target(host).is_some() {
            mob.set_target(host, None);
        }
        mob.stop(host);
    }
    true
}

pub(super) fn provoke(entity: u32) {
    if let Ok(mut aggro) = AGGRO.lock()
        && !aggro.contains(&entity)
    {
        aggro.push(entity);
    }
}

pub(super) fn calm(entity: u32) {
    if let Ok(mut aggro) = AGGRO.lock() {
        aggro.retain(|id| *id != entity);
    }
}

pub fn forget() {
    super::hoard::forget();
    if let Ok(mut aggro) = AGGRO.lock() {
        aggro.clear();
    }
    if let Ok(mut hurt) = HURT_BY.lock() {
        *hurt = None;
    }
    if let Ok(mut called) = CALLED.lock() {
        *called = None;
    }
    if let Ok(mut next) = NEXT_SHOT.lock() {
        *next = None;
    }
    if let Ok(mut flights) = FLIGHTS.lock() {
        *flights = None;
    }
    if let Ok(mut struck) = STRUCK.lock() {
        struck.clear();
    }
}

const GRUDGE: u8 = 100;

static HURT_BY: Mutex<Option<HashMap<u32, (u32, u8)>>> = Mutex::new(None);

fn provoked(demon: EntityRef, enemy: EntityRef) -> bool {
    HURT_BY.lock().is_ok_and(|hurt| {
        hurt.as_ref()
            .and_then(|hurt| hurt.get(&demon.id()))
            .is_some_and(|(by, _)| *by == enemy.id())
    })
}

fn called(host: &dyn Host, name: &str, enemy: EntityRef) -> bool {
    let hurt: Vec<u32> = HURT_BY.lock().map_or_else(
        |_| Vec::new(),
        |hurt| {
            hurt.iter()
                .flatten()
                .filter(|(_, (by, _))| *by == enemy.id())
                .map(|(demon, _)| *demon)
                .collect()
        },
    );
    hurt.into_iter().any(|id| {
        let kind = host.entity(id).and_then(|other| other.kind(host));
        kind.is_some_and(|kind| {
            let kind = kind.id(host);
            let grunts = name.starts_with(mobs_a::GRUNT.name) && kind.starts_with(PREFIX);
            grunts || kind.strip_prefix("blood_rust:") == Some(name)
        })
    })
}

fn rally(host: &mut dyn ServerHost, grunt: EntityRef) {
    let Some(mob) = host.mob(grunt) else {
        return;
    };
    if grunt.tick_count(host).is_none_or(|ticks| ticks % 10 != 0) || mob.target(host).is_some() {
        return;
    }
    let hurt: Vec<(u32, u32)> = HURT_BY.lock().map_or_else(
        |_| Vec::new(),
        |hurt| {
            hurt.iter()
                .flatten()
                .map(|(id, (by, _))| (*id, *by))
                .collect()
        },
    );
    let enemy = hurt.into_iter().find_map(|(id, by)| {
        let other = host.entity(id)?;
        let near = other.level(host)? == grunt.level(host)?
            && far(other.position(host)?, grunt.position(host)?) <= CALL;
        if !near || !other.kind(host)?.id(host).starts_with(PREFIX) {
            return None;
        }

        host.entity(by)
            .filter(|enemy| attackable(host, *enemy))
            .and_then(|enemy| host.living(enemy))
    });
    if enemy.is_some() {
        mob.set_target(host, enemy);
    }
}

pub(super) fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

fn raise_alarm(host: &mut dyn ServerHost, grunt: EntityRef) {
    let fresh = HURT_BY.lock().ok().and_then(|hurt| {
        let (by, left) = *hurt.as_ref()?.get(&grunt.id())?;
        (left == GRUDGE).then_some(by)
    });
    let enemy = fresh
        .and_then(|by| host.entity(by))
        .filter(|enemy| attackable(host, *enemy))
        .filter(|enemy| {
            enemy
                .kind(&*host)
                .is_some_and(|kind| !kind.id(&*host).starts_with(PREFIX))
        });
    if let Some(enemy) = enemy {
        super::hoard::alarm(host, grunt, enemy);
    }
}

fn calm_down(demon: u32) {
    if let Ok(mut hurt) = HURT_BY.lock()
        && let Some(hurt) = hurt.as_mut()
        && let Some((_, left)) = hurt.get_mut(&demon)
    {
        *left -= 1;
        if *left == 0 {
            hurt.remove(&demon);
        }
    }
}

fn aggressive(demon: EntityRef) -> bool {
    AGGRO.lock().is_ok_and(|aggro| aggro.contains(&demon.id()))
}

fn mend(host: &mut dyn ServerHost, demon: EntityRef) {
    if demon.tick_count(host).is_some_and(|ticks| ticks % 100 == 0)
        && !aggressive(demon)
        && let Some(living) = host.living(demon)
    {
        living.heal(host, 1.0);
    }
}

pub fn change_target(host: &dyn Host, event: &LivingChangeTargetEvent<'_>) -> Flow {
    let Some(target) = *event.new_target else {
        return Flow::Continue;
    };
    let id = event
        .mob
        .entity()
        .kind(host)
        .map(|kind| kind.id(host))
        .unwrap_or_default();
    let Some(name) = id.strip_prefix("blood_rust:") else {
        return Flow::Continue;
    };

    if name.starts_with(mobs_a::GRUNT.name)
        && target
            .entity()
            .kind(host)
            .is_some_and(|kind| kind.id(host).starts_with(PREFIX))
    {
        return Flow::Cancel;
    }
    if !name.ends_with("_elemental")
        && DEMONS.iter().any(|demon| demon.name == name)
        && (target.player(host).is_none()
            || name == "bile_demon"
            || !aggressive(event.mob.entity()))
        && !DEFENDING.load(Ordering::Relaxed)
        && !provoked(event.mob.entity(), target.entity())
        && !called(host, name, target.entity())
    {
        return Flow::Cancel;
    }
    Flow::Continue
}

static INFLICTING: AtomicBool = AtomicBool::new(false);

pub fn hit(event: &mut LivingIncomingDamageEvent<'_>, level: &mut dyn LevelRandomHost) {
    let source = &event.source;
    let hurt_demon = row(event.kind);
    if source.causing != 0
        && hurt_demon.is_some()
        && let Ok(mut hurt) = HURT_BY.lock()
    {
        hurt.get_or_insert_with(Default::default)
            .insert(event.entity as u32, (source.causing as u32, GRUDGE));
    }
    if hurt_demon.is_some_and(Demon::tameable)
        && let Ok(mut struck) = STRUCK.lock()
        && !struck.contains(&(event.entity as u32))
    {
        struck.push(event.entity as u32);
    }
    if hurt_demon.is_some_and(|demon| demon.tameable() || demon.name.ends_with("_elemental")) {
        let by_player = level
            .hit_mut()
            .and_then(|hit| {
                hit.causing()?
                    .attribute_value("minecraft:block_interaction_range")
            })
            .is_some();
        if source.causing != 0 && !by_player {
            let damage = event.container.new_damage();
            event.container.set_new_damage((damage + 1.0) / 2.0);
        }
    }
    if source.causing == 0 || source.direct != source.causing {
        return;
    }
    let grunt_victim = event.kind.starts_with(PREFIX);
    let Some(hit) = level.hit_mut() else {
        return;
    };
    let Some(kind) = hit.causing().and_then(|attacker| attacker.kind()) else {
        return;
    };
    let Some(victim) = hit.victim().map(|victim| victim.entity()) else {
        return;
    };
    let Ok(mut seen) = SEEN.lock() else {
        return;
    };
    let Some(&(_, demon)) = seen.kinds.iter().find(|(known, _)| *known == kind) else {
        return;
    };

    if (grunt_victim && demon.is_grunt())
        || (demon.name.ends_with("_elemental") && !INFLICTING.load(Ordering::Relaxed))
    {
        event.container.set_new_damage(0.0);
        return;
    }
    let fed = seen.hunger.is_some_and(|key| {
        hit.victim()
            .is_some_and(|victim| victim.effect(key).is_none())
    });
    for effect in demon.on_hit {
        if let Hit::Lift(speed) | Hit::Kick(speed) = *effect {
            hit.entity_push(victim, [0.0, f64::from(speed), 0.0]);
        }
    }
    seen.marked
        .get_or_insert_with(Default::default)
        .insert(event.entity as u32, (demon, fed));
}

fn burn(host: &mut dyn ServerHost, entity: EntityRef, ticks: i32) {
    if entity.fire_ticks(host).is_none_or(|left| left < ticks) {
        entity.set_remaining_fire_ticks(host, ticks);
    }
}

fn afflict(host: &mut dyn ServerHost, entity: EntityRef, (demon, fed): Mark) {
    if fed {
        let key = host.effect_key("minecraft:hunger");
        if let (Some(key), Some(living)) = (key, host.living(entity)) {
            living.remove_effect(host, key);
        }
    }
    if matches!(demon.melee, Melee::Roll { .. }) {
        entity.play_sound(host, PUNCH, 1.0, 1.0);
    }
    for effect in demon.on_hit {
        match *effect {
            Hit::Burn(ticks) => burn(host, entity, ticks as i32),

            Hit::Potion { ticks, level, .. } => {
                let key = host.effect_key("minecraft:slowness");
                if let (Some(key), Some(living)) = (key, host.living(entity)) {
                    let effect =
                        ActiveEffect::new(key, ticks as i32, level as i32, false, true, true);
                    living.add_effect(host, &effect);
                }
            }
            Hit::Lift(_) | Hit::Kick(_) | Hit::Damage(_) => {}
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    let marked = SEEN.lock().ok().and_then(|mut seen| {
        seen.marked
            .as_mut()
            .and_then(|marked| marked.remove(&event.entity))
    });
    if let (Some(mark), Some(entity)) = (marked, host.entity(event.entity)) {
        afflict(host, entity, mark);
    }
    let Some(demon) = row(event.kind) else {
        return;
    };
    let Some(entity) = host.entity(event.entity) else {
        return;
    };

    if let Some(mob) = host.mob(entity)
        && mob.persistence_required(host) == Some(false)
    {
        mob.set_persistence_required(host);
    }
    let sitting = demon.tameable() && sits(host, entity);
    let elemental = demon.name.ends_with("_elemental");
    if !sitting && !elemental {
        serve_owner(host, entity);
    }
    roll_blow(host, entity, demon);
    mend(host, entity);
    if demon.is_grunt() {
        super::hoard::tick(host, entity);
        raise_alarm(host, entity);
    }
    calm_down(event.entity);
    fireproof(host, entity, demon);
    let hunger = host.effect_key("minecraft:hunger");
    if let (Some(kind), Ok(mut seen)) = (entity.kind(host), SEEN.lock()) {
        if !seen.kinds.iter().any(|(known, _)| *known == kind) {
            seen.kinds.push((kind, demon));
        }
        seen.hunger = hunger;
    }
    if demon.is_grunt() {
        rally(host, entity);
        answer_call(host, entity);

        if demon.name.ends_with("_wind") {
            entity.reset_fall_distance(host);
        }
    }
    if elemental {
        stalk(host, entity, demon);
    } else if !sitting && let Some(waits) = mobs_a::named(demon.name).and_then(|mob| mob.shoots) {
        stand_and_shoot(host, entity, demon, waits);
    }
    if demon.name == "ice_demon" {
        freeze(host, entity);
    }
}

pub(super) fn call(entity: u32, to: [f64; 3]) {
    if let Ok(mut called) = CALLED.lock() {
        called
            .get_or_insert_with(Default::default)
            .insert(entity, (to, CALL_TICKS));
    }
}

fn answer_call(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some((to, left)) = CALLED
        .lock()
        .ok()
        .and_then(|mut called| called.as_mut()?.remove(&entity.id()))
    else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let arrived = entity
        .position(host)
        .is_none_or(|at| far(at, to) <= CALL_NEAR);
    if arrived || left <= 0 || mob.target(host).is_some() {
        return;
    }
    if left % FOLLOW_EVERY == 0 {
        mob.move_to(host, to, 1.0);
    }
    if let Ok(mut called) = CALLED.lock() {
        called
            .get_or_insert_with(Default::default)
            .insert(entity.id(), (to, left - 1));
    }
}

fn freeze(host: &mut dyn ServerHost, entity: EntityRef) {
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let cells = {
        let mut view = acts::view(host, level);
        mobs_a::frost(at)
            .filter(|_| view.random() < FREEZE)
            .map(|pos| Act::Freeze { pos })
            .collect()
    };
    acts::carry_out(host, level, cells);
}

fn take_aim(entity: u32, ticks: i32, wait: i32, sees: bool) -> (bool, bool, bool) {
    let Ok(mut aims) = NEXT_SHOT.lock() else {
        return (false, false, false);
    };
    let (next, seen) = aims
        .get_or_insert_with(Default::default)
        .entry(entity)
        .or_insert((ticks + wait, None));
    let spotted = sees && seen.is_none();
    *seen = sees.then(|| seen.unwrap_or(ticks));
    let steady = seen.is_some_and(|since| ticks - since >= STEADY_SIGHT);
    let due = ticks >= *next;
    if due {
        *next = ticks + wait;
    }
    (spotted, steady, due)
}

fn roll_blow(host: &mut dyn ServerHost, entity: EntityRef, demon: &Demon) {
    let Melee::Roll { base, spread } = demon.melee else {
        return;
    };
    if entity.tick_count(host).is_none_or(|ticks| ticks % 10 != 0) {
        return;
    }
    if let (Some(level), Some(living)) = (entity.level(host), host.living(entity)) {
        let damage = base + mobs_a::roll(acts::view(host, level).random(), spread);
        living.set_attribute_base(host, "minecraft:attack_damage", f64::from(damage));
    }
}

fn hold_fire(entity: u32) {
    if let Ok(mut next) = NEXT_SHOT.lock()
        && let Some(next) = next.as_mut()
    {
        next.remove(&entity);
    }
}

fn brawl(host: &mut dyn ServerHost, mob: MobRef, brawls: bool) {
    let goal = GoalSpec::MeleeAttack {
        speed: BRAWL_SPEED,
        follow_unseen: false,
    };
    let has = mob
        .goals(host)
        .unwrap_or_default()
        .iter()
        .any(|own| own.id == goal.id());
    if brawls && !has {
        mob.add_goal(host, 5, &goal);
    } else if has && !brawls {
        mob.remove_goal(host, goal.id());
    }
}

fn stand_and_shoot(host: &mut dyn ServerHost, entity: EntityRef, demon: &Demon, waits: [u32; 2]) {
    let (Some(mob), Some(living)) = (host.mob(entity), host.living(entity)) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        hold_fire(entity.id());
        return;
    };
    if mob.no_ai(host) == Some(true) {
        return;
    }
    let (Some(level), Some(at), Some(to), Some(ticks)) = (
        entity.level(host),
        entity.position(host),
        target.position(host),
        entity.tick_count(host),
    ) else {
        return;
    };
    let far = far(to, at);
    if demon.is_grunt() {
        let close = far < BRAWL;
        let player = host
            .living(target)
            .is_some_and(|target| target.player(host).is_some());
        brawl(host, mob, close && player);
        if close {
            hold_fire(entity.id());
            return;
        }
    }
    let sees = living.has_line_of_sight(host, target) == Some(true);
    let wait = mobs_a::wait(waits, far, RANGE);
    let (spotted, steady, due) = take_aim(entity.id(), ticks, wait, sees);
    if far <= RANGE && steady {
        mob.stop(host);
    } else if spotted || ticks % FOLLOW_EVERY == 0 {
        mob.move_to(host, to, 1.0);
    }
    let height = target
        .bounding_box(host)
        .map_or(1.8, |[low, high]| high[1] - low[1]);
    let aim = [to[0], mobs_a::aim(to[1], height), to[2]];
    mob.look_at(host, aim);
    if !due || far > RANGE || !sees {
        return;
    }
    if demon.name == "winged_fire_demon" {
        let (sound, volume) = FIREBALL;
        let pitch = {
            let mut view = acts::view(host, level);
            1.0 + 0.2 * (view.random() - view.random()) as f32
        };
        level.play_sound(host, sound, at, SoundSource::Hostile, volume, pitch);
    }
    fire(host, level, entity, demon, at, aim);
}

fn fireproof(host: &mut dyn ServerHost, entity: EntityRef, demon: &Demon) {
    if !demon.fire_immune {
        return;
    }
    let (Some(key), Some(living)) = (
        host.effect_key("minecraft:fire_resistance"),
        host.living(entity),
    ) else {
        return;
    };
    if living.effect(&*host, key).is_none() {
        let effect = ActiveEffect::new(key, i32::MAX, 0, false, false, false);
        living.add_effect(host, &effect);
    }
}

fn serve_owner(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(owner_id) = owner_of(host, entity) else {
        return;
    };
    let Some(owner) = host.entity_by_uuid(EntityUuid(owner_id)) else {
        return;
    };
    let dimension = |host: &dyn ServerHost, of: EntityRef| {
        of.level(host).map(|level| level.dimension_id().to_owned())
    };
    if dimension(host, owner) != dimension(host, entity) {
        return;
    }
    let (Some(mob), Some(owner_living)) = (host.mob(entity), host.living(owner)) else {
        return;
    };
    let target = mob.target(host);
    if target == Some(owner_living) {
        mob.set_target(host, None);
    }
    let defend = owner_living
        .last_attacker(host)
        .or(owner_living.last_hurt_mob(host).map(|(hurt, _)| hurt))
        .filter(|enemy| *enemy != owner && *enemy != entity)
        .filter(|enemy| {
            let kind = enemy.kind(&*host).map(|kind| kind.id(&*host));
            let tamed = host
                .living(*enemy)
                .is_some_and(|enemy| enemy.is_tamed(host) == Some(true));
            match kind.as_deref() {
                Some("minecraft:creeper" | "minecraft:ghast") => false,
                Some(
                    "minecraft:horse"
                    | "minecraft:donkey"
                    | "minecraft:mule"
                    | "minecraft:skeleton_horse"
                    | "minecraft:zombie_horse",
                ) => !tamed,
                _ => true,
            }
        })
        .and_then(|enemy| host.living(enemy));

    let defend = defend.filter(|enemy| owner_of(host, enemy.entity()) != Some(owner_id));
    if let Some(enemy) = defend {
        if target != Some(enemy) {
            DEFENDING.store(true, Ordering::Relaxed);
            mob.set_target(host, Some(enemy));
            DEFENDING.store(false, Ordering::Relaxed);
        }
        return;
    }
    if target.is_some() && target != Some(owner_living) {
        return;
    }
    let (Some(at), Some(to)) = (entity.position(host), owner.position(host)) else {
        return;
    };
    let far = (0..3).map(|a| (to[a] - at[a]).powi(2)).sum::<f64>().sqrt();
    if far > FOLLOW_FAR
        && entity
            .tick_count(host)
            .is_some_and(|ticks| ticks % FOLLOW_EVERY == 0)
        && !mob.move_to(host, to, 1.0)
        && far >= RECALL_FAR
        && owner.on_ground(host) == Some(true)
    {
        entity.teleport_to(host, to, None);
    }
}

fn fire(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    demon: &Demon,
    at: [f64; 3],
    aim: [f64; 3],
) {
    let Ranged::Projectile {
        kind, speed, arg_a, ..
    } = demon.ranged
    else {
        return;
    };
    let eyes = f64::from(demon.height) * 0.8 - 0.1;
    let line = [aim[0] - at[0], aim[1] - at[1] - eyes, aim[2] - at[2]];
    let length = line.iter().map(|v| v * v).sum::<f64>().sqrt().max(1.0e-6);
    let flat = line[0].hypot(line[2]).max(1.0e-6);
    let [ahead_x, ahead_z] = [line[0] / flat, line[2] / flat];
    let caster = Caster {
        body: entity.id(),

        at: [
            at[0] + ahead_x + ahead_z * 0.16,
            at[1] + eyes - 1.42,
            at[2] + ahead_z - ahead_x * 0.16,
        ],
        look: line.map(|v| v / length),
    };
    let damage = arg_a;
    let shot = match kind {
        "fire" => Shot::Fire { damage },
        "ice" => Shot::Ice { damage },
        "explosion" => Shot::Explosion {
            damage,
            env_damage: false,
        },
        "wind_gust" => Shot::WindGust { strength: damage },
        "mud" => Shot::Mud {
            damage,
            blind: false,
        },
        _ => Shot::Holy { damage },
    };
    projectile::throw(
        host,
        level,
        Throw::ahead(shot),
        &caster,
        f64::from(speed),
        0.0,
    );
}

fn stalk(host: &mut dyn ServerHost, entity: EntityRef, demon: &Demon) {
    if host.mob(entity).and_then(|mob| mob.no_ai(host)) == Some(true) {
        return;
    }
    let (Some(level), Some(living), Some(at), Some(ticks)) = (
        entity.level(host),
        host.living(entity),
        entity.position(host),
        entity.tick_count(host),
    ) else {
        return;
    };
    let mut flight = FLIGHTS
        .lock()
        .ok()
        .and_then(|flights| flights.as_ref()?.get(&entity.id()).copied())
        .unwrap_or_default();

    entity.reset_fall_distance(host);
    let (chance, long, strong) = RETORT;
    if living.health(host) <= living.max_health(host).map(|most| most / 2.0)
        && acts::view(host, level).random() < chance
        && let Some(key) = host.effect_key("blood_rust:reciprocation")
    {
        let effect = ActiveEffect::new(key, long, strong, false, true, true);
        living.add_effect(host, &effect);
    }

    let mut speed = entity.velocity(host).unwrap_or_default();
    speed[1] = elementals::even_drag(speed[1]);
    let mut ahead = far(flight.waypoint, at);
    if elementals::spent(ahead) {
        flight.waypoint = roam(host, level, at);
        ahead = far(flight.waypoint, at);
    }
    let line = [0, 1, 2].map(|a| flight.waypoint[a] - at[a]);
    if flight.course <= 0 {
        flight.course += 2 + mobs_a::roll(acts::view(host, level).random(), 5) as i32;
        if clear(host, level, entity, line, ahead) {
            speed = elementals::push(speed, line, ahead);
        } else {
            flight.waypoint = roam(host, level, at);
        }
    }
    flight.course -= 1;

    if flight.target.is_none() || (ticks as u32).is_multiple_of(SEARCH_EVERY) {
        flight.target = nearest(host, entity, at).map(|other| other.id());
    }
    let aimed = flight
        .target
        .and_then(|id| host.entity(id))
        .filter(|other| attackable(host, *other))
        .and_then(|other| Some((other, other.position(host)?)));
    let (mut sees, mut away) = (false, 0.0);

    let mut faces = [speed[0], speed[2]];
    if let Some((other, to)) = aimed {
        let height = other
            .bounding_box(host)
            .map_or(1.8, |[low, high]| high[1] - low[1]);
        let line_to = [
            to[0] - at[0],
            to[1] + height / 2.0 - at[1] - 0.5,
            to[2] - at[2],
        ];
        away = far(line_to, [0.0; 3]);
        faces = [line_to[0], line_to[2]];
        sees = living.has_line_of_sight(host, other) == Some(true);
        if flight.course <= 0 {
            flight.waypoint = if clear(host, level, entity, line, away) {
                to
            } else {
                roam(host, level, at)
            };
            speed = elementals::push(speed, line_to, (ahead * ahead).max(1.0));
        }
    }
    entity.set_velocity(host, speed);
    if faces != [0.0; 2] {
        let yaw = (-faces[0].atan2(faces[1])).to_degrees() as f32;
        entity.set_rotation(host, yaw, 0.0);
        entity.set_head_yaw(host, yaw);
    }

    let (next, attack) = charge(flight.counter, sees, away);
    flight.counter = next;
    if let Ok(mut flights) = FLIGHTS.lock() {
        flights
            .get_or_insert_with(Default::default)
            .insert(entity.id(), flight);
    }
    if let Some((other, _)) = aimed.filter(|_| attack) {
        let (sound, volume) = CRY;
        level.play_sound(host, sound, at, SoundSource::Hostile, volume, 1.0);
        inflict(host, entity, other, demon);
    }
}

fn roam(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> [f64; 3] {
    let mut view = acts::view(host, level);
    elementals::roam(at, || view.random())
}

fn clear(
    host: &dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    line: [f64; 3],
    distance: f64,
) -> bool {
    let Some([low, high]) = entity.bounding_box(host) else {
        return false;
    };
    elementals::steps(line, distance).all(|[x, y, z]| {
        let space = [
            low[0] + x,
            low[1] + y,
            low[2] + z,
            high[0] + x,
            high[1] + y,
            high[2] + z,
        ];
        level.no_collision(host, Some(entity), space) == Some(true)
    })
}

fn attackable(host: &dyn ServerHost, entity: EntityRef) -> bool {
    let Some(living) = host.living(entity) else {
        return false;
    };
    match living.player(host) {
        Some(player) => {
            player.is_creative(host) != Some(true) && player.is_spectator(host) != Some(true)
        }
        None => host.mob(entity).is_some(),
    }
}

fn nearest(host: &mut dyn ServerHost, entity: EntityRef, at: [f64; 3]) -> Option<EntityRef> {
    let level = entity.level(host)?;
    level
        .entities_in(host, at.map(|v| v - SEARCH), at.map(|v| v + SEARCH))
        .unwrap_or_default()
        .into_iter()
        .filter(|other| *other != entity && attackable(host, *other))
        .filter_map(|other| Some((far(other.position(host)?, at), other)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, other)| other)
}

fn inflict(host: &mut dyn ServerHost, entity: EntityRef, target: EntityRef, demon: &Demon) {
    for effect in demon.on_hit {
        match *effect {
            Hit::Burn(ticks) => burn(host, target, ticks as i32),
            Hit::Damage(amount) => {
                INFLICTING.store(true, Ordering::Relaxed);
                target.hurt(host, "minecraft:mob_attack", amount, None, Some(entity));
                INFLICTING.store(false, Ordering::Relaxed);
            }
            Hit::Lift(speed) => {
                let [x, y, z] = target.velocity(host).unwrap_or_default();
                let lifted = [x, y + f64::from(speed), z];
                match host.living(target).and_then(|living| living.player(host)) {
                    Some(player) => {
                        player.set_velocity(host, lifted);
                    }
                    None => {
                        target.set_velocity(host, lifted);
                    }
                }
            }
            Hit::Potion {
                ref potion,
                ticks,
                level,
            } => {
                let key = host.effect_key(elementals::effect_id(potion));
                if let (Some(key), Some(living)) = (key, host.living(target)) {
                    let effect =
                        ActiveEffect::new(key, ticks as i32, level as i32, false, true, true);
                    living.add_effect(host, &effect);
                }
            }
            Hit::Kick(_) => {}
        }
    }
}
