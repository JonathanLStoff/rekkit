//! The Dart Launcher: the iron guardian's shots, the dart in the air and in a block, and its looks.
//!
//! The goal walks, looks and counts down; it cannot write the world, so it leaves the shot to the guardian's
//! tick by a note in [`LAUNCHERS`]. The dart is an arrow on the snowball template: before each of its ticks this
//! file works out the arrow's own step and gives the engine the velocity that makes it.

use super::render::{self, Motion};
use super::{body, guard};
use crate::glue::client::particles;
use crate::glue::entities::at_rest::{self, Rest, landing};
use mod_api::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use tc::golems::state::{Accessory, DART_INTERVAL, DART_RANGE, DART_SPEED, GolemKind, GolemState};

pub const DART: &str = "thaumrust_3:golem_dart";

/// Nearer than this, squared, it strikes instead.
const TOO_NEAR_SQ: f64 = 10.0;
/// Every how many ticks it asks for the way anew.
const ASK_TICKS: u32 = 5;

/// What the engine does to a thrown entity's velocity between `entity_tick_pre` and the move.
const ENGINE_GRAVITY: f64 = 0.03;
const ENGINE_DRAG: f64 = 0.99;
const ENGINE_WATER_DRAG: f64 = 0.8;

const GRAVITY: f64 = 0.05;
const DEFAULT_DAMAGE: f64 = 2.0;
const REST_TICKS: i32 = 1200;
/// The ticks a dart cannot hit who shot it.
const OWNER_SAFE_TICKS: i32 = 5;
const SHAKE_TICKS: f32 = 7.0;
/// How long a burning dart sets its victim on fire.
const BURN_TICKS: i32 = 100;

static BUBBLE: OnceLock<ParticleKey> = OnceLock::new();
static SMOKE: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = BUBBLE.set(r.particle_key("minecraft:bubble"));
    let _ = SMOKE.set(r.particle_key("minecraft:smoke"));
    r.entity_part(&body::entity_id(GolemKind::IronGuardian), Launcher);
    let item = r.item_key(DART);
    r.item_part(item, DartPicture);
}

/// The dart's item is only what the engine's thrown type must name: nobody can throw it by hand.
struct DartPicture;

#[mod_api::horizon_part]
impl ItemPart for DartPicture {
    fn use_item(&self, _: HostSide<'_>, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        Some(InteractionResult::Fail)
    }
}

// The shooter.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shooter {
    /// It wears a Dart Launcher, as of its last tick.
    armed: bool,
    /// Whom to shoot at in this tick.
    shoot: Option<u32>,
}

static LAUNCHERS: Mutex<BTreeMap<u32, Shooter>> = Mutex::new(BTreeMap::new());

fn launchers() -> MutexGuard<'static, BTreeMap<u32, Shooter>> {
    LAUNCHERS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `entity_leave_level`.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    if body::kind_of(event.kind) == Some(GolemKind::IronGuardian) {
        launchers().remove(&event.entity);
    }
}

struct Launcher;

#[mod_api::horizon_part]
impl EntityPart for Launcher {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(2, Shoot::default());
    }

    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        let entity = event.entity;
        let Some(golem) = body::state(host, entity) else {
            return;
        };
        let now = Shooter {
            armed: golem.accessories.has(Accessory::DartLauncher),
            shoot: None,
        };
        let before = launchers().insert(entity.id(), now);
        if let Some(foe) = before.and_then(|before| before.shoot)
            && now.armed
            && entity.is_alive(&*host) == Some(true)
            && let Some(foe) = host.entity(foe)
        {
            shoot(host, &golem, entity, foe);
        }
    }
}

/// Shoots one dart from `golem`'s eyes at `foe`.
fn shoot(host: &mut dyn ServerHost, golem: &GolemState, entity: EntityRef, foe: EntityRef) {
    let (Some(level), Some(at), Some(eyes), Some(there), Some(aim)) = (
        entity.level(&*host),
        entity.position(&*host),
        entity.eye_position(&*host),
        foe.position(&*host),
        foe.eye_position(&*host),
    ) else {
        return;
    };
    let Some((from, way)) = launch([at[0], eyes[1], at[2]], [there[0], aim[1], there[2]]) else {
        return;
    };
    let gauss = level.with_random(host, |random| [(); 3].map(|()| random.next_gaussian()));
    let motion = throw(
        way,
        gauss.unwrap_or_default(),
        f64::from(golem.dart_spread()),
        f64::from(DART_SPEED),
    );
    let dimension = host.dimension().to_owned();
    let Some(id) = host.summon(&dimension, DART, from, moving(motion)) else {
        log::warn!("an iron guardian's dart was not shot");
        return;
    };
    // The engine drops keys it does not know from a new entity's data, so the damage goes here. A dart that has
    // ticked already keeps the rest of its state.
    let holder = Holder::Entity(id);
    let begun = FLIGHT.get_existing(host, holder).ok().flatten();
    if let Err(error) = FLIGHT.set(host, holder, shot_by(golem, begun)) {
        log::error!("a golem dart's damage was not kept: {error:?}");
    }
    let shot = host.entity(id).and_then(|dart| host.projectile(dart));
    if let Some(shot) = shot {
        shot.set_owner(host, Some(entity));
    }
    let [draw] = draws(host, level);
    level.play_sound(
        host,
        "thaumrust_3:golemironshoot",
        at,
        SoundSource::Neutral,
        0.5,
        1.0 / (draw * 0.4 + 0.6),
    );
    render::start(host, entity, Motion::LeftArm);
}

fn moving(motion: [f64; 3]) -> Compound {
    let motion = motion.map(|c| Tag::Double(c.to_bits()));
    [("Motion".into(), Tag::List(motion.into()))].into()
}

/// The state of a dart that `golem` shot; `begun` is what the dart already has.
fn shot_by(golem: &GolemState, begun: Option<Dart>) -> Dart {
    Dart {
        damage: f64::from(golem.dart_damage()),
        ..begun.unwrap_or_default()
    }
}

/// Where a dart starts and which way it goes, from the shooter's to the target's eyes (each above its feet).
/// None for a target straight above or below.
fn launch(eyes: [f64; 3], target: [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
    let y = eyes[1] - 0.1;
    let [x, z] = [target[0] - eyes[0], target[2] - eyes[2]];
    let far = x.hypot(z);
    if far < 1.0e-7 {
        return None;
    }
    let from = [eyes[0] + x / far / 5.0, y, eyes[2] + z / far / 5.0];
    // A little higher the farther it is, for the fall.
    Some((from, [x, target[1] - 0.7 - y + far * 0.2, z]))
}

/// Goes after the target the guardian chose and shoots at it, until it is near enough to strike.
#[derive(Default)]
struct Shoot {
    foe: Option<u32>,
    /// Ticks in sight of the target until the next dart.
    wait: u32,
    age: u32,
}

/// One tick in sight of the target: true when a dart is due.
fn count_down(wait: &mut u32, distance_sq: f64) -> bool {
    *wait = wait.saturating_sub(1);
    let due = *wait == 0 && distance_sq <= f64::from(DART_RANGE).powi(2);
    if due {
        *wait = DART_INTERVAL;
    }
    due
}

/// Whether a target this far off, squared, is one to shoot at and not to strike.
fn far_enough(distance_sq: f64) -> bool {
    distance_sq >= TOO_NEAR_SQ
}

/// From the guardian's feet to the target's, squared.
fn distance_sq(cx: &GoalContext<'_>, foe: EntityRef) -> Option<f64> {
    let at = cx.mob().entity().position(cx.host())?;
    let there = foe.position(cx.host())?;
    Some((0..3).map(|i| (at[i] - there[i]).powi(2)).sum())
}

impl Shoot {
    fn foe(&self, cx: &GoalContext<'_>) -> Option<EntityRef> {
        let foe = cx.host().entity(self.foe?)?;
        (foe.is_alive(cx.host()) == Some(true)).then_some(foe)
    }
}

impl Goal for Shoot {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let me = cx.mob().entity();
        let armed = launchers().get(&me.id()).is_some_and(|own| own.armed);
        let target = guard::target(me).filter(|_| armed);
        let Some(foe) = target.and_then(|id| cx.host().entity(id)) else {
            return false;
        };
        let fits = distance_sq(cx, foe).is_some_and(far_enough);
        if fits {
            self.foe = Some(foe.id());
        }
        fits
    }

    /// Its walk does not hold it: the original asks a navigator that golems do not use. So it leaves a foe that
    /// came near to the melee goal at once.
    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.can_use(cx)
    }

    fn start(&mut self, _: &mut GoalContext<'_>) {
        self.wait = DART_INTERVAL / 2;
        self.age = 0;
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let Some(foe) = self.foe(cx) else { return };
        let me = cx.mob().entity();
        if self.age.is_multiple_of(ASK_TICKS)
            && let Some(there) = foe.position(cx.host())
        {
            cx.move_to(there, 1.0);
        }
        self.age = self.age.wrapping_add(1);
        let own = cx.host().living(me);
        if own.and_then(|own| own.has_line_of_sight(cx.host(), foe)) != Some(true) {
            return;
        }
        if let Some(eyes) = foe.eye_position(cx.host()) {
            cx.look_at(eyes);
        }
        let Some(far) = distance_sq(cx, foe) else {
            return;
        };
        if count_down(&mut self.wait, far)
            && let Some(own) = launchers().get_mut(&me.id())
        {
            own.shoot = Some(foe.id());
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        self.foe = None;
        cx.stop_navigation();
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_shoot"
    }
}

// What a dart remembers.

#[derive(Clone, Debug, PartialEq)]
struct Dart {
    damage: f64,
    /// It has moved since it was made or came loose: drag and gravity apply before the next step.
    flown: bool,
    air: i32,
    /// The block it sticks in and that block's state, and for how long.
    on: Option<([i32; 3], String)>,
    rest: i32,
}

impl Default for Dart {
    fn default() -> Self {
        Self {
            damage: DEFAULT_DAMAGE,
            flown: false,
            air: 0,
            on: None,
            rest: 0,
        }
    }
}

static FLIGHT: AttachmentType<Dart> = AttachmentType {
    namespace: "thaumrust_3",
    name: "golem_dart",
    default: Dart::default,
    codec: Some(AttachmentCodec {
        encode: |dart| Ok(dart.save()),
        decode: |nbt| Ok(Dart::load(nbt)),
    }),
    copy_on_death: false,
    sync: false,
};

fn double(nbt: &Compound, key: &str) -> Option<f64> {
    match nbt.get(&key.into()) {
        Some(Tag::Double(bits)) => Some(f64::from_bits(*bits)),
        _ => None,
    }
}

fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

impl Dart {
    fn save(&self) -> Compound {
        let mut nbt = Compound::default();
        nbt.insert("damage".into(), Tag::Double(self.damage.to_bits()));
        nbt.insert("flown".into(), Tag::Byte(i8::from(self.flown)));
        nbt.insert("air".into(), Tag::Int(self.air));
        nbt.insert("rest".into(), Tag::Int(self.rest));
        if let Some(([x, y, z], state)) = &self.on {
            nbt.insert("x".into(), Tag::Int(*x));
            nbt.insert("y".into(), Tag::Int(*y));
            nbt.insert("z".into(), Tag::Int(*z));
            nbt.insert("on".into(), Tag::String(state.as_str().into()));
        }
        nbt
    }

    fn load(nbt: &Compound) -> Self {
        let pos = (int(nbt, "x"), int(nbt, "y"), int(nbt, "z"));
        let on = match (pos, nbt.get(&"on".into())) {
            ((Some(x), Some(y), Some(z)), Some(Tag::String(state))) => {
                state.to_string().ok().map(|state| ([x, y, z], state))
            }
            _ => None,
        };
        Self {
            damage: double(nbt, "damage").unwrap_or(DEFAULT_DAMAGE),
            flown: matches!(nbt.get(&"flown".into()), Some(Tag::Byte(1))),
            air: int(nbt, "air").unwrap_or(0),
            on,
            rest: int(nbt, "rest").unwrap_or(0),
        }
    }
}

/// How a dart sticks in a block, for its renderer: it has no speed left to tell its direction by.
static STUCK: AttachmentType<Rest> = AttachmentType {
    namespace: "thaumrust_3",
    name: "golem_dart_stuck",
    default: Rest::default,
    codec: Some(AttachmentCodec {
        encode: |stuck| Ok(stuck.save()),
        decode: |nbt| Rest::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: true,
};

// The arrow's rules, without the game.

fn length(v: [f64; 3]) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

/// A direction made a throw: normalised, spread by a gaussian draw an axis, times the speed.
fn throw(way: [f64; 3], gauss: [f64; 3], spread: f64, speed: f64) -> [f64; 3] {
    let far = length(way);
    if far == 0.0 {
        return [0.0; 3];
    }
    std::array::from_fn(|i| (way[i] / far + gauss[i] * 0.0075 * spread) * speed)
}

/// What a hit takes: speed times damage, rounded up. Through f32, so that a stray last bit does not count.
fn hit_damage(speed: f64, damage: f64) -> f32 {
    ((speed * damage) as f32).ceil()
}

/// Drag, then gravity, between two steps.
fn slowed(v: [f64; 3], wet: bool) -> [f64; 3] {
    let drag = if wet { 0.8 } else { 0.99 };
    [v[0] * drag, v[1] * drag - GRAVITY, v[2] * drag]
}

/// The velocity to give the engine so that, its own gravity and drag applied, the dart moves by `step`.
fn for_engine(step: [f64; 3], wet: bool) -> [f64; 3] {
    let drag = if wet { ENGINE_WATER_DRAG } else { ENGINE_DRAG };
    let [x, y, z] = step.map(|c| c / drag);
    [x, y + ENGINE_GRAVITY, z]
}

/// An arrow's yaw and pitch, in degrees, for its motion. None for one that does not move.
fn heading(v: [f64; 3]) -> Option<[f64; 2]> {
    (length(v) > 1.0e-4).then(|| at_rest::direction(v))
}

fn hit_pitch(draw: f32) -> f32 {
    1.2 / (draw * 0.2 + 0.9)
}

/// How far, in degrees, a dart swings `ticks` after it struck a block.
fn shake(ticks: f32) -> f32 {
    let left = SHAKE_TICKS - ticks;
    if left <= 0.0 {
        return 0.0;
    }
    -(left * 3.0).sin() * left
}

// The dart's hooks.

/// `projectile_impact`: the dart finds its own hits, so the engine's never count. True cancels the impact.
pub fn impact(event: &ProjectileImpactEvent<'_>) -> bool {
    event.kind == DART
}

/// `entity_tick_pre`. True cancels the engine's tick of the entity.
pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) -> bool {
    if event.kind != DART {
        return false;
    }
    let (Some(level), Some(entity)) = (host.level(event.dimension), host.entity(event.entity))
    else {
        return false;
    };
    let holder = Holder::Entity(entity.id());
    // One that no guardian shot, as by `/summon`, has none yet.
    let begun = FLIGHT.get_existing(host, holder).ok().flatten();
    let mut dart = begun.unwrap_or_default();
    let (alive, still) = if dart.on.is_some() {
        (stick(host, level, entity, &mut dart), true)
    } else {
        (fly(host, level, entity, &mut dart), false)
    };
    if !alive {
        entity.discard(host);
        return true;
    }
    if let Err(error) = FLIGHT.set(host, holder, dart) {
        log::error!("a golem dart's data was not saved: {error:?}");
    }
    still
}

/// A tick in a block: gone after a minute, loose again once the block changes. False when it is gone.
fn stick(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, dart: &mut Dart) -> bool {
    let Some((pos, state)) = &dart.on else {
        return true;
    };
    entity.set_velocity(host, [0.0; 3]);
    if state_name(host, level, *pos) == *state {
        // Its client must not let it fall.
        entity.set_no_gravity(host, true);
        dart.rest += 1;
        return dart.rest < REST_TICKS;
    }
    entity.set_no_gravity(host, false);
    if let Err(error) = STUCK.remove(host, Holder::Entity(entity.id())) {
        log::error!("a loose golem dart still looks stuck: {error:?}");
    }
    if let Some(at) = entity.position(&*host) {
        at_rest::tell(host, level, entity, at, None);
    }
    *dart = Dart {
        damage: dart.damage,
        ..Dart::default()
    };
    true
}

/// A tick in the air. False when the dart is spent.
fn fly(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, dart: &mut Dart) -> bool {
    let Some(at) = entity.position(&*host) else {
        return true;
    };
    let wet = entity.is_in_water(&*host).unwrap_or(false);
    let mut v = entity.velocity(&*host).unwrap_or_default();
    if dart.flown {
        v = slowed(v, wet);
    }
    dart.flown = true;
    dart.air += 1;
    if wet && let Some(ty) = BUBBLE.get() {
        let from = add(at, v.map(|c| c * -0.25));
        let options = ParticleOptions::simple(*ty);
        level.send_particles(host, &options, None, from, [0.0; 3], 0.0, 4);
    }

    let clip = level.clip(&*host, at, add(at, v), ClipBlock::Collider, ClipFluid::None);
    let wall = clip.filter(|hit| !hit.miss);
    let end = wall.as_ref().map_or(add(at, v), |hit| hit.location);
    let mut alive = true;
    if let Some(victim) = first_hit(host, level, entity, dart.air, at, end) {
        alive = strike(host, level, entity, victim, dart, &mut v, at);
    } else if let Some(hit) = wall {
        let turn = heading(v).unwrap_or_default();
        dart.on = Some((hit.block, state_name(host, level, hit.block)));
        dart.rest = 0;
        let since = level.game_time(&*host).unwrap_or(0);
        v = landing(at, hit.location);
        let stuck = Rest {
            since,
            at: add(at, v),
            turn,
        };
        if let Err(error) = STUCK.set(host, Holder::Entity(entity.id()), stuck) {
            log::error!("how a golem dart sticks was not kept: {error:?}");
        }
        at_rest::tell(host, level, entity, at, Some(stuck));
        hit_sound(host, level, at);
    }
    entity.set_velocity(host, for_engine(v, wet));
    alive
}

/// The nearest creature or vehicle between `from` and `to`.
fn first_hit(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dart: EntityRef,
    air: i32,
    from: [f64; 3],
    to: [f64; 3],
) -> Option<EntityRef> {
    let owner = host.projectile(dart).and_then(|shot| shot.owner(&*host));
    let hits = level.ray_trace_entities(&*host, from, to, 0.3, Some(dart))?;
    hits.into_iter().map(|hit| hit.entity).find(|&entity| {
        let safe = owner == Some(entity) && air < OWNER_SAFE_TICKS;
        !safe && can_be_hit(host, entity)
    })
}

fn can_be_hit(host: &dyn ServerHost, entity: EntityRef) -> bool {
    if host.living(entity).is_some() {
        return entity.is_alive(host).unwrap_or(false);
    }
    let kind = kind_of(host, entity);
    ["boat", "raft", "minecart", "end_crystal"]
        .iter()
        .any(|end| kind.ends_with(end))
}

fn kind_of(host: &dyn ServerHost, entity: EntityRef) -> String {
    let kind = entity.kind(host);
    kind.map(|kind| kind.id(host)).unwrap_or_default()
}

/// Hurts `victim`. False when the dart is spent on it; one it cannot hurt throws it back.
fn strike(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    victim: EntityRef,
    dart: &mut Dart,
    v: &mut [f64; 3],
    at: [f64; 3],
) -> bool {
    let amount = hit_damage(length(*v), dart.damage);
    let owner = host.projectile(entity).and_then(|shot| shot.owner(&*host));
    let causing = owner.or(Some(entity));
    let burns = entity.fire_ticks(&*host).is_some_and(|ticks| ticks > 0);
    let enderman = kind_of(host, victim) == "minecraft:enderman";
    if burns && !enderman {
        victim.set_remaining_fire_ticks(host, BURN_TICKS);
    }
    let hurt = victim.hurt(host, "minecraft:arrow", amount, Some(entity), causing);
    if hurt != Some(true) {
        *v = v.map(|c| c * -0.1);
        dart.air = 0;
        return true;
    }
    hit_sound(host, level, at);
    // An enderman does not stop it, as in the original.
    enderman
}

fn hit_sound(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) {
    let [draw] = draws(host, level);
    let source = SoundSource::Neutral;
    level.play_sound(
        host,
        "minecraft:entity.arrow.hit",
        at,
        source,
        1.0,
        hit_pitch(draw),
    );
}

/// `N` draws from 0 to 1.
fn draws<const N: usize>(host: &mut dyn ServerHost, level: LevelRef) -> [f32; N] {
    let drawn = level.with_random(host, |random| [(); N].map(|()| random.next_float()));
    drawn.unwrap_or([0.5; N])
}

fn state_name(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> String {
    let state = level.block_state(host, pos);
    state
        .and_then(|state| host.block_state_string(state))
        .unwrap_or_default()
}

// The client.

/// How far around the viewer new darts are looked for: beyond where the engine shows particles, so that one that
/// only comes into view makes no smoke.
const SMOKE_RANGE: f64 = 64.0;

/// `client_tick_post`: five puffs of smoke behind a dart when it is first seen.
pub fn client_tick(host: &mut dyn ClientHost) {
    static SEEN: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());
    let viewer = host.local_player().map(|player| player.entity());
    let Some((level, eye)) = viewer.and_then(|v| Some((v.level(host)?, v.position(host)?))) else {
        SEEN.lock().unwrap_or_else(PoisonError::into_inner).clear();
        return;
    };
    let from = eye.map(|c| c - SMOKE_RANGE);
    let to = eye.map(|c| c + SMOKE_RANGE);
    let around = level.entities_in(host, from, to).unwrap_or_default();
    let darts: Vec<EntityRef> = around
        .into_iter()
        .filter(|entity| entity.kind(host).is_some_and(|kind| kind.id(host) == DART))
        .collect();
    let now = darts.iter().map(|dart| dart.id()).collect();
    let before = std::mem::replace(
        &mut *SEEN.lock().unwrap_or_else(PoisonError::into_inner),
        now,
    );
    for dart in darts {
        if !before.contains(&dart.id()) {
            smoke(host, dart);
        }
        at_rest::watch(host, dart, &STUCK, |_, _| true, at_rest::direction);
    }
}

fn smoke(host: &mut dyn ClientHost, dart: EntityRef) {
    let (Some(ty), Some(at), Some(v)) = (SMOKE.get(), dart.position(host), dart.velocity(host))
    else {
        return;
    };
    let options = ParticleOptions::simple(*ty);
    let from = add(at, v.map(|c| c / -1.5));
    for _ in 0..5 {
        let d: [f32; 6] = particles::draws();
        let speed = std::array::from_fn(|i| v[i] / 9.0 + f64::from(d[2 * i] - d[2 * i + 1]) * 0.02);
        host.add_particle(&options, from, speed);
    }
}

/// The original draws the game's own arrow, darkened.
const TEXTURE: &str = "entity/projectiles/arrow";
const TINT: u32 = 0x80_8099;
/// The size of a texel of the model.
const TEXEL: f32 = 0.025_625;

/// `register_entity_renderers`.
pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(DART.into(), Arc::new(Look));
}

/// `register_entity_render_state_modifiers`: tells the renderer which way the dart points.
pub fn render_states(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    event.modifiers.register(DART.into(), Arc::new(Pointing));
}

struct Pointing;

impl EntityRenderStateModifier for Pointing {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        if let Some(stuck) = at_rest::of(host, entity, &STUCK)? {
            stuck.show(host, entity, values);
        } else if let Some(turn) = entity.velocity(host).and_then(heading) {
            at_rest::show_turn(turn, values);
        }
        Ok(())
    }
}

struct Look;

impl EntityRenderer for Look {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let swing = at_rest::lain(entity, draw).map_or(0.0, shake);
        let [yaw, pitch] = at_rest::turn(entity);
        at_rest::draw_at_rest(entity, draw);
        draw.rotate_about([0.0, 1.0, 0.0], yaw - 90.0, [0.0; 3]);
        draw.rotate_about([0.0, 0.0, 1.0], pitch + swing, [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], 45.0, [0.0; 3]);
        draw.scale([TEXEL * 0.75, TEXEL, TEXEL]);
        draw.translate([-4.0, 0.0, 0.0]);
        let mut drawn = draw.quad(TEXTURE, FEATHERS, [0.0, 2.5, 2.5, 5.0], TINT);
        for _ in 0..4 {
            draw.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
            drawn &= draw.quad(TEXTURE, SHAFT, [0.0, 0.0, 8.0, 2.5], TINT);
        }
        if drawn {
            Ok(())
        } else {
            Err(format!("no sprite {TEXTURE}"))
        }
    }
}

/// The arrow's back, across it.
const FEATHERS: [[f32; 3]; 4] = [
    [-7.0, -2.0, -2.0],
    [-7.0, 2.0, -2.0],
    [-7.0, 2.0, 2.0],
    [-7.0, -2.0, 2.0],
];

/// One of its four sides along it, the point at +x. Off the middle by a hair: two sides share each plane, and
/// the original shows each from its own front only.
const SHAFT: [[f32; 3]; 4] = [
    [-8.0, -2.0, 0.02],
    [-8.0, 2.0, 0.02],
    [8.0, 2.0, 0.02],
    [8.0, -2.0, 0.02],
];

#[cfg(test)]
mod tests {
    use super::*;
    use rekkit_core::{grid::BlockPos, side::Direction};
    use tc::golems::state::Core;

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-9)
    }

    #[test]
    fn a_dart_hurts_for_its_speed_times_its_damage_rounded_up() {
        assert_eq!(hit_damage(1.5, 1.6), 3.0);
        assert_eq!(hit_damage(1.5, 3.9), 6.0);
        assert_eq!(hit_damage(1.6, DEFAULT_DAMAGE), 4.0);
        // A guardian's: 0.4 x its strength of 4, or 6 with the strength core.
        assert_eq!(hit_damage(1.6, f64::from(4.0_f32 * 0.4)), 3.0);
        assert_eq!(hit_damage(1.6, f64::from(6.0_f32 * 0.4)), 4.0);
        assert_eq!(hit_damage(1.0, DEFAULT_DAMAGE), 2.0);
    }

    #[test]
    fn a_dart_keeps_the_damage_of_the_guardians_core() {
        let guardian = |core| {
            let home = BlockPos::new(0, 0, 0);
            GolemState::new(GolemKind::IronGuardian, core, home, Direction::Up)
        };
        let plain = shot_by(&guardian(Core::Basic), None);
        assert_eq!(plain.damage, f64::from(4.0_f32 * 0.4));
        let strong = guardian(Core::Strength);
        let shot = shot_by(&strong, None);
        assert_eq!(shot.damage, f64::from(6.0_f32 * 0.4));
        // Saved with the chunk and loaded again.
        assert_eq!(Dart::load(&shot.save()), shot);
        // One that ticked before it was told its damage flies on.
        let begun = Dart {
            flown: true,
            air: 1,
            ..Dart::default()
        };
        let told = shot_by(&strong, Some(begun));
        assert_eq!((told.damage, told.flown, told.air), (shot.damage, true, 1));
    }

    #[test]
    fn it_starts_a_fifth_of_a_block_ahead_and_aims_higher_the_farther() {
        let eyes = [1.0, 65.0, 1.0];
        let shot = launch(eyes, [1.0, 65.0, 11.0]);
        assert!(shot.is_some_and(|(from, way)| {
            close(from, [1.0, 64.9, 1.2]) && close(way, [0.0, 0.1 - 0.7 + 2.0, 10.0])
        }));
        assert_eq!(launch(eyes, [1.0, 80.0, 1.0]), None);
    }

    #[test]
    fn a_throw_has_its_speed_and_spreads_by_the_draw() {
        assert!((length(throw([3.0, 1.0, 2.0], [0.0; 3], 7.0, 1.6)) - 1.6).abs() < 1.0e-9);
        let wide = throw([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 7.0, 1.6);
        let narrow = throw([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 3.5, 1.6);
        assert!((wide[0] - 2.0 * narrow[0]).abs() < 1.0e-9);
    }

    #[test]
    fn the_first_dart_comes_after_15_ticks_and_the_next_after_30() {
        let mut wait = DART_INTERVAL / 2;
        let shots: Vec<u32> = (1..=80).filter(|_| count_down(&mut wait, 100.0)).collect();
        assert_eq!(shots, [15, 45, 75]);
    }

    #[test]
    fn it_shoots_no_farther_than_12_blocks_but_at_once_in_range() {
        let mut wait = 1;
        assert!(!count_down(&mut wait, 144.1));
        assert!(count_down(&mut wait, 144.0));
        assert!(!count_down(&mut wait, 144.0));
    }

    #[test]
    fn it_leaves_a_near_foe_to_the_melee_goal() {
        assert!(!far_enough(9.9));
        assert!(far_enough(10.0));
        // No upper bound: it walks up to one out of range.
        assert!(far_enough(400.0));
    }

    #[test]
    fn the_engine_moves_a_dart_by_the_step_it_was_given() {
        for (wet, drag) in [(false, ENGINE_DRAG), (true, ENGINE_WATER_DRAG)] {
            let step = [0.3, -0.7, 1.5];
            let [x, y, z] = for_engine(step, wet);
            let moved = [x * drag, (y - ENGINE_GRAVITY) * drag, z * drag];
            assert!(close(moved, step));
        }
    }

    #[test]
    fn a_dart_slows_and_falls_between_steps() {
        assert!(close(slowed([1.0, 1.0, 0.0], false), [0.99, 0.94, 0.0]));
        assert!(close(slowed([1.0, 1.0, 0.0], true), [0.8, 0.75, 0.0]));
    }

    #[test]
    fn a_dart_points_where_it_flies() {
        let points = |v, yaw: f64, pitch: f64| {
            heading(v).is_some_and(|[y, p]| (y - yaw).abs() < 1.0e-9 && (p - pitch).abs() < 1.0e-9)
        };
        assert!(points([0.0, 0.0, 1.0], 0.0, 0.0));
        assert!(points([1.0, 0.0, 0.0], 90.0, 0.0));
        assert!(points([0.0, -1.0, 1.0], 0.0, -45.0));
        assert_eq!(heading([0.0; 3]), None);
    }

    #[test]
    fn a_dart_swings_for_seven_ticks() {
        assert!(shake(0.5) != 0.0 && shake(0.5).abs() <= 7.0);
        assert_eq!(shake(7.0), 0.0);
        assert_eq!(shake(500.0), 0.0);
    }

    #[test]
    fn a_dart_saves_and_loads() {
        let dart = Dart {
            damage: 2.4,
            flown: true,
            air: 4,
            on: Some(([1, -2, 3], "minecraft:stone".into())),
            rest: 17,
        };
        assert_eq!(Dart::load(&dart.save()), dart);
        assert_eq!(Dart::load(&Compound::default()), Dart::default());
    }

    #[test]
    fn the_goal_has_a_name_the_body_keeps() {
        assert!(Shoot::default().name().starts_with("golem_"));
    }
}
