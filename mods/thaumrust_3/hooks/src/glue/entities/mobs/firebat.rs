//! Glue for the fire bat.
//!
//! A living type on the blaze template, which gives it its fire immunity, its harm from water and rain, its drag and
//! its fall. The template's goals are removed when one joins: `think`, after each tick of the template, hangs, flies
//! and attacks as the original does. The client part draws it, trails its smoke and flame, and drops the
//! template's own smoke and burning sound.

use crate::glue::entities::credit::count_as_a_players;
use mod_api::*;
use std::collections::BTreeMap;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

pub const FIREBAT: &str = "thaumrust_3:firebat";

const HANGING: i8 = 1;
const SUMMONED: i8 = 2;

const HEIGHT: f64 = 0.9;
/// It lets go of its perch when any player is this near.
const WAKES: f64 = 4.0;
/// How far it finds a player to attack.
const SEES: f64 = 12.0;
/// The attack's reach, or 1.1 times the target's width if that is more.
const REACH: f64 = 2.5;
const ATTACK_TICKS: i32 = 20;
const BLAST: f32 = 1.5;
/// Its half forward input in the air, as the original's movement scales it.
const PUSH: f64 = 0.5 * 0.98 * 0.02;
/// What is left of its vertical speed after each tick.
const LIFT_DRAG: f64 = 0.6;
/// `LevelEvent.SOUND_BAT_LIFTOFF`, 1015 in the original's game.
const LIFTOFF: i32 = 1025;

static SMOKE: OnceLock<ParticleKey> = OnceLock::new();
static LARGE_SMOKE: OnceLock<ParticleKey> = OnceLock::new();
static FLAME: OnceLock<ParticleKey> = OnceLock::new();

/// Registers the fire bat.
pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.entity_part(FIREBAT, Firebat);
    let _ = SMOKE.set(r.particle_key("minecraft:smoke"));
    let _ = LARGE_SMOKE.set(r.particle_key("minecraft:large_smoke"));
    let _ = FLAME.set(r.particle_key("minecraft:flame"));
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the original saves of it. The entity's own data has both too, as `BatFlags` and `damBonus`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bat {
    flags: i8,
    bonus: i8,
}

impl Bat {
    /// A new one hangs.
    const NEW: Self = Self {
        flags: HANGING,
        bonus: 0,
    };

    fn hangs(self) -> bool {
        self.flags & HANGING != 0
    }

    fn summoned(self) -> bool {
        self.flags & SUMMONED != 0
    }

    fn hanging(self, hangs: bool) -> Self {
        let flags = if hangs {
            self.flags | HANGING
        } else {
            self.flags & !HANGING
        };
        Self { flags, ..self }
    }

    fn bite(self) -> f32 {
        if self.summoned() {
            2.0 + f32::from(self.bonus)
        } else {
            1.0
        }
    }

    fn burn_ticks(self) -> i32 {
        if self.summoned() { 80 } else { 40 }
    }

    fn write(self) -> Compound {
        [
            ("BatFlags".into(), Tag::Byte(self.flags)),
            ("damBonus".into(), Tag::Byte(self.bonus)),
        ]
        .into()
    }

    /// None if `nbt` has no `BatFlags`.
    fn read(nbt: &Compound) -> Option<Self> {
        let byte = |key: &str| match nbt.get(&key.into()) {
            Some(Tag::Byte(value)) => Some(*value),
            Some(Tag::Short(value)) => Some(*value as i8),
            Some(Tag::Int(value)) => Some(*value as i8),
            _ => None,
        };
        Some(Self {
            flags: byte("BatFlags")?,
            bonus: byte("damBonus").unwrap_or(0),
        })
    }
}

/// Synced: the client draws a hanging one head down.
static BAT: AttachmentType<Bat> = AttachmentType {
    namespace: "thaumrust_3",
    name: "firebat",
    default: || Bat::NEW,
    codec: Some(AttachmentCodec {
        encode: |bat| Ok(bat.write()),
        decode: |nbt| Bat::read(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: true,
};

/// What it has in mind. The original does not save this either.
#[derive(Clone, Copy, Debug, Default)]
struct Mind {
    target: Option<u32>,
    /// Ticks until it can attack again.
    rest: i32,
    /// The cell it flies to while it has no target.
    course: Option<[i32; 3]>,
}

static MIND: AttachmentType<Mind> = AttachmentType {
    namespace: "thaumrust_3",
    name: "firebat_mind",
    default: Mind::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

/// Who hit each fire bat since its last tick, 0 for nobody. The damage hook cannot write the entity it is about.
static HITS: Mutex<BTreeMap<u32, u32>> = Mutex::new(BTreeMap::new());

// The rules, without the game.

/// Java's `Math.signum`: 0 for 0.
fn sign(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v.signum() }
}

/// The speed it moves with next, flying at what is `to` away, from the speed the last tick left it.
fn steer(v: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    let toward = |v: f64, to: f64, top: f64| v + (sign(to) * top - v) * 0.1;
    let x = toward(v[0], to[0], 0.5);
    let y = toward(v[1] * LIFT_DRAG, to[1], 0.7);
    let z = toward(v[2], to[2], 0.5);
    let flat = x.hypot(z);
    let push = if flat > 0.0 { PUSH / flat } else { 0.0 };
    [x + x * push, y, z + z * push]
}

/// The speed to give the entity so that it moves by `v`: the template slows a fall in the air before it moves.
fn before_template(v: [f64; 3], on_ground: bool) -> [f64; 3] {
    let y = if v[1] < 0.0 && !on_ground {
        v[1] / 0.6
    } else {
        v[1]
    };
    [v[0], y, v[2]]
}

fn yaw(v: [f64; 3]) -> f32 {
    v[2].atan2(v[0]).to_degrees() as f32 - 90.0
}

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}

fn apart(a: [f64; 3], b: [f64; 3]) -> f64 {
    let [x, y, z] = [0, 1, 2].map(|i| a[i] - b[i]);
    (x * x + y * y + z * z).sqrt()
}

fn near(a: [i32; 3], b: [i32; 3]) -> bool {
    apart(a.map(f64::from), b.map(f64::from)) < 2.0
}

/// The height of its feet when it hangs in the cell of `y`.
fn perch(y: f64) -> f64 {
    y.floor() + 1.0 - HEIGHT
}

/// Whether it reaches a target `distance` away: `width` is the target's, the heights are feet and top.
fn reaches(distance: f64, width: f64, own: [f64; 2], target: [f64; 2]) -> bool {
    distance < REACH.max(width * 1.1) && target[1] > own[0] && target[0] < own[1]
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Attack {
    Blast,
    Bite,
    Burn,
}

/// `tenth` is a draw of 0 to 9.
fn choose(tenth: i32, coin: bool) -> Attack {
    match (tenth, coin) {
        (0, _) => Attack::Blast,
        (_, true) => Attack::Bite,
        (_, false) => Attack::Burn,
    }
}

/// Whether one may spawn under light `light` and sky light `sky`, by the original's three draws: 0 to 6, 0 to 7
/// and 0 to 31.
fn dark_enough(sky: i32, light: i32, draws: [i32; 3]) -> bool {
    light <= draws[0] && light <= draws[1] && sky <= draws[2]
}

/// What never hurts it: fire, explosions, and a fall, which the original's does not feel. Water and rain do hurt it,
/// 1 of drowning a hit (`EntityFireBat#c`), as the template's do.
fn harmless(damage_type: &str) -> bool {
    let name = damage_type.strip_prefix("minecraft:");
    let name = name.unwrap_or(damage_type);
    matches!(
        name,
        "in_fire"
            | "campfire"
            | "on_fire"
            | "lava"
            | "hot_floor"
            | "fireball"
            | "unattributed_fireball"
            | "explosion"
            | "player_explosion"
            | "bad_respawn_point"
            | "fall"
    )
}

// The server.

/// `entity_join_level`: takes the template's goals away and reads what it is from its data.
pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.kind != FIREBAT {
        return;
    }
    lock(&HITS).remove(&event.entity);
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    if let Some(mob) = host.mob(entity) {
        for goal in mob.goals(host).unwrap_or_default() {
            mob.remove_goal(host, goal.id);
        }
        for goal in mob.target_goals(host).unwrap_or_default() {
            mob.remove_target_goal(host, goal.id);
        }
    }
    let holder = Holder::Entity(entity.id());
    let named = entity.nbt(host).as_ref().and_then(Bat::read);
    let bat = named.or_else(|| BAT.get_existing(host, holder).ok().flatten());
    let _ = BAT.set(host, holder, bat.unwrap_or(Bat::NEW));
}

/// Keeps `bat`, also in the entity's own data. That reloads the entity, which forgets its hurt cooldown.
fn keep(host: &mut dyn ServerHost, entity: EntityRef, bat: Bat) {
    let _ = BAT.set(host, Holder::Entity(entity.id()), bat);
    let cooldown = entity.damage_cooldown_time(host);
    if entity.merge_nbt(host, bat.write())
        && let Some(ticks) = cooldown
    {
        entity.set_damage_cooldown_time(host, ticks);
    }
}

/// Makes a fire bat at `at`, already flying: one that is `summoned` bites for 2 plus `bonus`, dies when it has no
/// `target` and drops nothing. None if the level would not have it.
pub fn spawn_firebat(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    summoned: bool,
    bonus: i8,
    target: Option<EntityRef>,
) -> Option<EntityRef> {
    let entity = level.spawn_mob(host, FIREBAT, at, SpawnReason::MobSummoned)?;
    let flags = if summoned { SUMMONED } else { 0 };
    keep(host, entity, Bat { flags, bonus });
    let mind = Mind {
        target: target.map(|target| target.id()),
        ..Mind::default()
    };
    let _ = MIND.set(host, Holder::Entity(entity.id()), mind);
    Some(entity)
}

/// `living_incoming_damage`: notes the hit for its next tick.
pub fn hurt(event: &LivingIncomingDamageEvent<'_>) {
    if event.kind == FIREBAT {
        let by = u32::try_from(event.source.causing).unwrap_or(0);
        lock(&HITS).insert(event.entity as u32, by);
    }
}

/// `entity_invulnerability_check`.
pub fn shrugs_off(event: &mut EntityInvulnerabilityCheckEvent<'_>) {
    if event.kind == FIREBAT && harmless(event.source.damage_type) {
        event.invulnerable = true;
    }
}

/// `entity_leave_level`: one hit and gone before its next tick.
pub fn gone(event: &EntityLeaveLevelEvent<'_>) {
    forget(event.kind, event.entity);
}

fn forget(kind: &str, entity: u32) {
    if kind == FIREBAT {
        lock(&HITS).remove(&entity);
    }
}

/// `server_stopped`.
pub fn stopped() {
    lock(&HITS).clear();
}

/// `living_drops`: a summoned one leaves nothing.
pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != FIREBAT {
        return;
    }
    lock(&HITS).remove(&event.entity);
    let bat = BAT.get_existing(host, Holder::Entity(event.entity));
    if bat.ok().flatten().is_some_and(Bat::summoned) {
        event.drops.clear();
    }
}

/// `mob_spawn_placement_check`: only in the dark, also from a spawner. The hook has no random of its own, so the
/// draws come from the place and the time.
pub fn may_spawn(host: &dyn Host, event: &mut MobSpawnPlacementCheckEvent<'_>) {
    if event.kind != FIREBAT {
        return;
    }
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let light = |layer| event.level.brightness(host, layer, pos).unwrap_or(15);
    let sky = light(LightLayer::Sky);
    let dimmed = sky - event.level.get_sky_darken(host).unwrap_or(0);
    let time = event.level.game_time(host).unwrap_or(0);
    if !dark_enough(sky, light(LightLayer::Block).max(dimmed), draws(time, pos)) {
        *event.result = SpawnCheck::Fail;
    }
}

fn draws(time: i64, pos: [i32; 3]) -> [i32; 3] {
    let mut seed = time as u64;
    for v in pos {
        // The steps of splitmix64.
        seed = (seed ^ v as u32 as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
        seed = (seed ^ (seed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        seed = (seed ^ (seed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        seed ^= seed >> 31;
    }
    [seed % 7, (seed >> 16) % 8, (seed >> 32) % 32].map(|draw| draw as i32)
}

struct Firebat;

#[mod_api::horizon_part]
impl EntityPart for Firebat {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        think(host, event.entity);
    }
}

fn random<T>(
    host: &mut dyn ServerHost,
    level: LevelRef,
    draw: impl FnOnce(&mut dyn FnMut(i32) -> i32) -> T,
) -> Option<T> {
    level.with_random(host, |random| {
        draw(&mut |bound| random.next_int_bound(bound).unwrap_or(0))
    })
}

fn think(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let hit = lock(&HITS).remove(&entity.id());
    let still = host.mob(entity).and_then(|mob| mob.no_ai(host));
    if still == Some(true) || entity.is_alive(host) != Some(true) {
        return None;
    }
    let level = entity.level(host)?;
    let at = entity.position(host)?;
    let holder = Holder::Entity(entity.id());
    let mut bat = BAT.get(host, holder).ok()?;
    let mut mind = MIND.get(host, holder).ok()?;
    let before = bat;

    if let Some(by) = hit {
        bat = bat.hanging(false);
        // Only a hit that did harm names an attacker.
        let attacker = host.living(entity).and_then(|own| own.last_attacker(host));
        if let Some(attacker) = attacker
            && attacker.id() == by
            && attacker != entity
        {
            mind.target = Some(by);
        }
    }

    mind.rest = (mind.rest - 1).max(0);
    let mut target = mind.target.and_then(|id| host.entity(id));
    match target {
        None if !bat.summoned() => target = prey(host, level, at),
        None => {}
        Some(found) if found.is_alive(host) == Some(true) => {
            let own = host.living(entity)?;
            if mind.rest == 0
                && own.has_line_of_sight(host, found) == Some(true)
                && within_reach(host, entity, found)
            {
                mind.rest = ATTACK_TICKS;
                if attack(host, level, entity, found, bat) == Attack::Blast {
                    return None;
                }
            }
        }
        Some(_) => target = None,
    }

    if bat.hangs() {
        let [x, y, z] = cell(at);
        let held = level.is_redstone_conductor(host, [x, y + 1, z]) == Some(true);
        if !held || player_within(host, level, at, WAKES) {
            bat = bat.hanging(false);
            level.level_event(host, LIFTOFF, [x, y, z], 0);
        } else if random(host, level, |draw| draw(200) == 0)? {
            let turned = random(host, level, |draw| draw(360))? as f32;
            entity.set_rotation(host, turned, 0.0);
        }
    } else {
        let to = match target {
            Some(target) => {
                let eye = target.eye_position(host)?;
                [0, 1, 2].map(|i| eye[i] - at[i])
            }
            None => {
                if bat.summoned() {
                    entity.hurt(host, "minecraft:generic", 2.0, None, None);
                    if entity.is_alive(host) != Some(true) {
                        return None;
                    }
                }
                let [x, y, z] = course(host, level, cell(at), &mut mind)?;
                [
                    f64::from(x) + 0.5 - at[0],
                    f64::from(y) + 0.1 - at[1],
                    f64::from(z) + 0.5 - at[2],
                ]
            }
        };
        let v = steer(entity.velocity(host)?, to);
        entity.set_rotation(host, yaw(v), 0.0);
        let ground = entity.on_ground(host) == Some(true);
        entity.set_velocity(host, before_template(v, ground));
        if target.is_none() && random(host, level, |draw| draw(100) == 0)? {
            let [x, y, z] = cell(at);
            let held = level.is_redstone_conductor(host, [x, y + 1, z]);
            bat = bat.hanging(held == Some(true));
        }
        if target.is_some_and(|target| untouchable(host, target)) {
            target = None;
        }
    }

    if bat.hangs() {
        entity.set_velocity(host, [0.0; 3]);
        let y = perch(at[1]);
        if (y - at[1]).abs() > 1e-4 {
            entity.teleport_to(host, [at[0], y, at[2]], None);
        }
    }
    mind.target = target.map(|target| target.id());
    if bat != before {
        keep(host, entity, bat);
    }
    let _ = MIND.set(host, holder, mind);
    Some(())
}

/// Where it flies to with no target: a cell of air near it, a new one now and then or when it is there.
fn course(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    mind: &mut Mind,
) -> Option<[i32; 3]> {
    let kept = mind
        .course
        .filter(|to| to[1] >= 1 && is_air(host, level, *to) && !near(*to, at));
    let next = random(host, level, |draw| {
        if let Some(kept) = kept
            && draw(30) != 0
        {
            return kept;
        }
        [
            at[0] + draw(7) - draw(7),
            at[1] + draw(6) - 2,
            at[2] + draw(7) - draw(7),
        ]
    })?;
    mind.course = Some(next);
    Some(next)
}

fn is_air(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let block = level.block(host, pos).map(|block| block.id(host));
    let airs = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
    block.is_some_and(|id| airs.contains(&id.as_str()))
}

fn player_of(host: &dyn ServerHost, entity: EntityRef) -> Option<PlayerRef> {
    let players = entity.level(host)?.online_players(host)?;
    players.into_iter().find(|player| player.entity() == entity)
}

/// Whose hits a summoned one's count as: the original names no player, but the loot tables of today want one.
fn nearest_player(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<PlayerRef> {
    let players = level.online_players(host)?.into_iter();
    let away = players.filter_map(|player| {
        let there = player.entity().position(host)?;
        Some((apart(there, at), player))
    });
    away.min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, player)| player)
}

/// A player no mob may hurt.
fn untouchable(host: &dyn ServerHost, entity: EntityRef) -> bool {
    player_of(host, entity)
        .and_then(|player| player.abilities(host))
        .is_some_and(|abilities| abilities.invulnerable)
}

fn player_within(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], range: f64) -> bool {
    let players = level.online_players(host).unwrap_or_default();
    players.into_iter().any(|player| {
        player.is_spectator(host) != Some(true)
            && player
                .entity()
                .position(host)
                .is_some_and(|there| apart(there, at) < range)
    })
}

/// The nearest player it may attack. It sees one that sneaks only from nearer.
fn prey(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<EntityRef> {
    let players = level.online_players(host)?;
    let seen = players.into_iter().filter_map(|player| {
        let entity = player.entity();
        let safe = player.abilities(host)?.invulnerable || player.is_spectator(host)?;
        let range = if entity.is_crouching(host)? {
            SEES * 0.8
        } else {
            SEES
        };
        let away = apart(entity.position(host)?, at);
        let sees = !safe && entity.is_alive(host)? && away < range;
        sees.then_some((away, entity))
    });
    seen.min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, entity)| entity)
}

fn within_reach(host: &dyn ServerHost, own: EntityRef, target: EntityRef) -> bool {
    let reach = || {
        let (a, b) = (own.bounding_box(host)?, target.bounding_box(host)?);
        let distance = apart(own.position(host)?, target.position(host)?);
        Some(reaches(
            distance,
            b[1][0] - b[0][0],
            [a[0][1], a[1][1]],
            [b[0][1], b[1][1]],
        ))
    };
    reach().unwrap_or(false)
}

fn attack(
    host: &mut dyn ServerHost,
    level: LevelRef,
    own: EntityRef,
    target: EntityRef,
    bat: Bat,
) -> Attack {
    let at = own.position(host).unwrap_or_default();
    if bat.summoned() {
        let player = nearest_player(host, level, at);
        count_as_a_players(host, target, player);
    }
    let drawn = random(host, level, |draw| {
        (choose(draw(10), draw(2) == 0), draw(1000), draw(1000))
    });
    let (attack, up, down) = drawn.unwrap_or((Attack::Bite, 0, 0));
    match attack {
        Attack::Blast => {
            target.set_damage_cooldown_time(host, 0);
            let blast = level.explode(
                host,
                Some(own),
                at,
                BLAST,
                false,
                ExplosionInteraction::None,
                ExplosionSettings::default(),
            );
            if let Err(error) = blast {
                log::error!("a fire bat did not explode at {at:?}: {error:?}");
            }
            own.discard(host);
        }
        Attack::Bite => {
            // The original's bite does not push.
            let v = target.velocity(host);
            let hurt = target.hurt(
                host,
                "minecraft:mob_attack",
                bat.bite(),
                Some(own),
                Some(own),
            );
            if let (Some(true), Some(v)) = (hurt, v) {
                match player_of(host, target) {
                    Some(player) => player.set_velocity(host, v),
                    None => target.set_velocity(host, v),
                };
            }
        }
        Attack::Burn => {
            let ticks = target.fire_ticks(host).unwrap_or(0).max(bat.burn_ticks());
            target.set_remaining_fire_ticks(host, ticks);
        }
    }
    let pitch = 0.9 + (up + down) as f32 / 2000.0 * 0.2;
    let sound = "minecraft:entity.bat.hurt";
    level.play_sound(host, sound, at, SoundSource::Hostile, 0.5, pitch);
    attack
}

// The client.

/// The feet of each fire bat the client has, and whether it hangs.
static SHOWN: Mutex<Vec<([f64; 3], bool)>> = Mutex::new(Vec::new());
/// Counts the idle sounds of hanging ones: three of four are not played.
static IDLE: AtomicU32 = AtomicU32::new(0);
/// How far around the viewer they trail smoke.
const SHOWN_RANGE: f64 = 64.0;

/// Whether `at` is in or just around the box of a fire bat with its feet at `feet`.
fn beside(feet: [f64; 3], at: [f64; 3]) -> bool {
    let [x, y, z] = [0, 1, 2].map(|i| at[i] - feet[i]);
    x.abs() < 1.0 && z.abs() < 1.0 && (-0.8..HEIGHT + 0.8).contains(&y)
}

/// `client_tick_post`: the smoke and the flame each trails.
pub fn client_tick(host: &mut dyn ClientHost) {
    static LAST: Mutex<Option<i64>> = Mutex::new(None);
    let viewer = host.local_player().map(|player| player.entity());
    let Some((level, eye)) = viewer.and_then(|v| Some((v.level(host)?, v.position(host)?))) else {
        lock(&SHOWN).clear();
        return;
    };
    // Nothing moves while the game is paused.
    let now = level.game_time(host);
    if std::mem::replace(&mut *lock(&LAST), now) == now {
        return;
    }
    let from = eye.map(|v| v - SHOWN_RANGE);
    let to = eye.map(|v| v + SHOWN_RANGE);
    let mut shown = Vec::new();
    for entity in level.entities_in(host, from, to).unwrap_or_default() {
        if entity
            .kind(host)
            .is_some_and(|kind| kind.id(host) == FIREBAT)
            && let Some(at) = entity.position(host)
        {
            let bat = BAT.get_existing(host, Holder::Entity(entity.id()));
            shown.push((at, bat.ok().flatten().is_some_and(Bat::hangs)));
        }
    }
    lock(&SHOWN).clone_from(&shown);
    let mut seed = now.unwrap_or(0);
    for (at, _) in shown {
        for key in [&SMOKE, &FLAME] {
            let Some(key) = key.get() else { continue };
            seed = seed.wrapping_add(1 << 32);
            let place = scatter(at, seed);
            host.add_particle(&ParticleOptions::simple(*key), place, [0.0; 3]);
        }
    }
}

/// A place in the middle of the fire bat at `feet`, up to a fifth of a block off.
fn scatter(feet: [f64; 3], seed: i64) -> [f64; 3] {
    let off = |axis| {
        let [_, a, b] = draws(seed, [axis, 0, 0]);
        let [_, c, _] = draws(seed, [axis, 1, 0]);
        (f64::from(a * 32 + b) - f64::from(c * 32 + b)) / 256.0 * 0.2
    };
    let [x, y, z] = feet;
    [x + off(0), y + HEIGHT / 2.0 + off(1), z + off(2)]
}

/// `client_particle_added`: the template's large smoke, which the original's has not.
pub fn hides_particle(event: &ClientParticleAddedEvent<'_>) -> bool {
    LARGE_SMOKE.get() == Some(&event.options.ty)
        && event.velocity == [0.0; 3]
        && lock(&SHOWN)
            .iter()
            .any(|(feet, _)| beside(*feet, event.position))
}

/// `play_sound`: no burning sound of the template, and a hanging one is mostly quiet.
pub fn hush(event: &mut PlaySoundEvent<'_>) {
    let Some(sound) = event.sound.as_ref().filter(|_| event.starting) else {
        return;
    };
    let silent = match sound.identifier.as_str() {
        // The template plays it half a block off on each axis.
        "minecraft:entity.blaze.burn" => {
            let at = sound.position.map(|v| v - 0.5);
            lock(&SHOWN).iter().any(|(feet, _)| beside(*feet, at))
        }
        "minecraft:entity.bat.ambient" => {
            let at = sound.position;
            let hangs = |(feet, hangs): &([f64; 3], bool)| *hangs && beside(*feet, at);
            lock(&SHOWN).iter().any(hangs)
                && !IDLE.fetch_add(1, Ordering::Relaxed).is_multiple_of(4)
        }
        _ => false,
    };
    if silent {
        *event.sound = None;
    }
}

const SKIN: &str = "thaumrust_3:entity/firebat";
/// The key of the hanging state among the render values.
const HANGS: &str = "thaumrust_3:hangs";
const FULL_LIGHT: u32 = 0xF0_00F0;
/// The hurt overlay's red, as a tint.
const HURT: u32 = 0xFF_B3B3;
const SIZE: f32 = 0.35;

/// `register_entity_renderers`.
pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(FIREBAT.into(), Arc::new(Look));
}

/// `register_entity_render_state_modifiers`.
pub fn render_states(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    event.modifiers.register(FIREBAT.into(), Arc::new(Perched));
}

struct Perched;

impl EntityRenderStateModifier for Perched {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let bats = host.query(&BAT).map_err(|error| format!("{error:?}"))?;
        if let Ok(Some(bat)) = bats.get(AttachmentHolder::Entity(entity))
            && bat.hangs()
        {
            values.set(HANGS, Tag::Byte(1));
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
        let Some(living) = &entity.living else {
            return Ok(());
        };
        let hangs = entity.values.get(HANGS).is_some();
        let tint = if living.has_red_overlay {
            HURT
        } else {
            0xFF_FFFF
        };
        let bob = if hangs {
            -0.1
        } else {
            (entity.age * 0.3).cos() * 0.1
        };
        let size = SIZE * living.scale;
        draw.push();
        draw.set_light(FULL_LIGHT);
        draw.translate([0.0, bob, 0.0]);
        draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        if living.death_time > 0.0 {
            // The original turns half round first, so what it turns one way about z goes the other way here.
            draw.rotate_about([0.0, 0.0, 1.0], -tipped(living.death_time), [0.0; 3]);
        }
        draw.scale([size, -size, -size]);
        draw.translate([0.0, -1.501, 0.0]);
        let body = posed(hangs, entity.age, living.y_rot, living.x_rot);
        let drawn = draw.model_part(&body, SKIN, tint);
        draw.pop();
        if drawn {
            Ok(())
        } else {
            Err(format!("no skin {SKIN}"))
        }
    }
}

/// How far a dying one has fallen on its side, in degrees.
fn tipped(death_time: f32) -> f32 {
    let part = (death_time - 1.0).max(0.0) / 20.0 * 1.6;
    part.sqrt().min(1.0) * 90.0
}

const RIGHT: [&str; 2] = ["right_wing", "outer_right_wing"];
const LEFT: [&str; 2] = ["left_wing", "outer_left_wing"];

/// `ModelFireBat` at `age` ticks, its head turned by `yaw` and `pitch` degrees.
fn posed(hangs: bool, age: f32, yaw: f32, pitch: f32) -> ModelPart {
    static MODEL: OnceLock<ModelPart> = OnceLock::new();
    let mut root = MODEL.get_or_init(build).clone();
    let flap = (age * 1.3).cos() * PI * 0.25;
    if let Some(head) = root.get_child_mut("head") {
        head.x_rot = pitch.to_radians();
        head.y_rot = yaw.to_radians();
        if hangs {
            head.y_rot = PI - head.y_rot;
            head.z_rot = PI;
            head.y = -2.0;
        }
    }
    if let Some(body) = root.get_child_mut("body") {
        body.x_rot = if hangs {
            PI
        } else {
            PI / 4.0 + (age * 0.1).cos() * 0.15
        };
        for ([inner, outer], side) in [(RIGHT, 1.0), (LEFT, -1.0)] {
            let Some(wing) = body.get_child_mut(inner) else {
                continue;
            };
            let fold = if hangs {
                (wing.x, wing.z, wing.x_rot) = (-3.0 * side, 3.0, -PI / 20.0);
                wing.y_rot = -PI * 0.4 * side;
                -1.727_876 * side
            } else {
                wing.y_rot = flap * side;
                flap * 0.5 * side
            };
            if let Some(tip) = wing.get_child_mut(outer) {
                tip.y_rot = fold;
            }
        }
    }
    root
}

fn build() -> ModelPart {
    let cubes = CubeListBuilder::create;
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let head = cubes()
        .tex_offs(0, 0)
        .add_box([-3.0, -3.0, -3.0], [6.0, 6.0, 6.0])
        .tex_offs(24, 0)
        .add_box([-4.0, -6.0, -2.0], [3.0, 4.0, 1.0])
        .mirror()
        .add_box([1.0, -6.0, -2.0], [3.0, 4.0, 1.0]);
    mesh.add_or_replace_child(root, "head", head, PartPose::ZERO);
    let body = cubes()
        .tex_offs(0, 16)
        .add_box([-3.0, 4.0, -3.0], [6.0, 12.0, 6.0])
        .tex_offs(0, 34)
        .add_box([-5.0, 16.0, 0.0], [10.0, 6.0, 1.0]);
    let body = mesh.add_or_replace_child(root, "body", body, PartPose::ZERO);

    let right = cubes()
        .tex_offs(42, 0)
        .add_box([-12.0, 1.0, 1.5], [10.0, 16.0, 1.0]);
    let right = mesh.add_or_replace_child(body, RIGHT[0], right, PartPose::ZERO);
    let tip = cubes()
        .tex_offs(24, 16)
        .add_box([-8.0, 1.0, 0.0], [8.0, 12.0, 1.0]);
    mesh.add_or_replace_child(right, RIGHT[1], tip, PartPose::offset(-12.0, 1.0, 1.5));

    let left = cubes()
        .tex_offs(42, 0)
        .mirror()
        .add_box([2.0, 1.0, 1.5], [10.0, 16.0, 1.0]);
    let left = mesh.add_or_replace_child(body, LEFT[0], left, PartPose::ZERO);
    let tip = cubes()
        .tex_offs(24, 16)
        .mirror()
        .add_box([0.0, 1.0, 0.0], [8.0, 12.0, 1.0]);
    mesh.add_or_replace_child(left, LEFT[1], tip, PartPose::offset(12.0, 1.0, 1.5));
    LayerDefinition::create(mesh, 64, 64).bake_root()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hits_of_a_bat_that_is_gone_are_forgotten() {
        let (gone, stays) = (4_000_000_001, 4_000_000_002);
        lock(&HITS).extend([(gone, 1), (stays, 2)]);
        forget(FIREBAT, gone);
        assert!(!lock(&HITS).contains_key(&gone));
        assert!(lock(&HITS).contains_key(&stays));
        stopped();
        assert!(lock(&HITS).is_empty());
    }

    #[test]
    fn a_summoned_one_bites_for_2_plus_its_bonus_and_burns_twice_as_long() {
        let wild = Bat { flags: 0, bonus: 3 };
        let summoned = Bat {
            flags: SUMMONED,
            bonus: 3,
        };
        assert_eq!((wild.bite(), wild.burn_ticks()), (1.0, 40));
        assert_eq!((summoned.bite(), summoned.burn_ticks()), (5.0, 80));
    }

    #[test]
    fn hanging_and_summoned_are_separate_bits_and_survive_a_save() {
        let bat = Bat {
            flags: SUMMONED,
            bonus: 7,
        };
        let hung = bat.hanging(true);
        assert_eq!(hung.flags, 3);
        assert_eq!(hung.hanging(false), bat);
        assert_eq!(Bat::read(&hung.write()), Some(hung));
        assert_eq!(Bat::read(&Compound::default()), None);
        assert!(Bat::NEW.hangs() && !Bat::NEW.summoned());
    }

    #[test]
    fn one_attack_in_ten_is_a_blast_and_the_rest_bite_or_burn() {
        let mut count = [0; 3];
        for tenth in 0..10 {
            for coin in [true, false] {
                count[choose(tenth, coin) as usize] += 1;
            }
        }
        assert_eq!(count, [2, 9, 9]);
    }

    #[test]
    fn reach_is_two_and_a_half_blocks_or_a_wide_targets_width() {
        let own = [0.0, 0.9];
        assert!(reaches(2.4, 0.6, own, [0.0, 1.8]));
        assert!(!reaches(2.5, 0.6, own, [0.0, 1.8]));
        assert!(reaches(4.0, 4.0, own, [0.0, 4.0]));
        assert!(!reaches(1.5, 0.6, own, [0.9, 2.7]));
    }

    /// Flies at a far target as the engine moves it: drag and gravity after each step.
    fn cruise(to: [f64; 3]) -> [f64; 3] {
        let mut v = [0.0; 3];
        let mut moved = v;
        for _ in 0..200 {
            moved = steer(v, to);
            v = [moved[0] * 0.91, (moved[1] - 0.08) * 0.98, moved[2] * 0.91];
        }
        moved
    }

    #[test]
    fn it_flies_at_the_originals_speed_and_climbs_slower_than_it_dives() {
        let up = cruise([9.0, 9.0, 0.0]);
        assert!((up[0] - 0.33).abs() < 0.01, "{up:?}");
        assert!((up[1] - 0.059).abs() < 0.002, "{up:?}");
        assert_eq!(up[2], 0.0);
        let down = cruise([-9.0, -9.0, 0.0]);
        assert!((down[1] + 0.238).abs() < 0.002, "{down:?}");
    }

    #[test]
    fn the_templates_slowed_fall_is_undone_only_in_the_air() {
        let v = before_template([0.1, -0.3, 0.0], false);
        assert!((v[1] * 0.6 + 0.3).abs() < 1e-9);
        assert_eq!(before_template([0.1, -0.3, 0.0], true)[1], -0.3);
        assert_eq!(before_template([0.1, 0.3, 0.0], false)[1], 0.3);
    }

    #[test]
    fn it_faces_where_it_flies() {
        assert_eq!(yaw([0.0, 0.0, 1.0]), 0.0);
        assert_eq!(yaw([-1.0, 0.0, 0.0]), 90.0);
    }

    #[test]
    fn it_hangs_with_its_head_at_the_block_above() {
        assert!((perch(2.0) - 2.1).abs() < 1e-9);
        assert_eq!(perch(perch(2.0)), perch(2.0));
    }

    #[test]
    fn it_spawns_only_under_light_of_6_or_less() {
        assert!(dark_enough(0, 6, [6, 7, 31]));
        assert!(!dark_enough(0, 7, [6, 7, 31]));
        assert!(!dark_enough(0, 1, [0, 7, 31]));
        assert!(!dark_enough(15, 0, [6, 7, 14]));
        let mut seen = [0; 7];
        for time in 0..7000 {
            let [a, b, c] = draws(time, [3, 40, -8]);
            assert!((0..8).contains(&b) && (0..32).contains(&c));
            seen[a as usize] += 1;
        }
        assert!(seen.iter().all(|n| (850..1150).contains(n)), "{seen:?}");
    }

    #[test]
    fn fire_blasts_and_falls_do_nothing_but_water_and_hits_do() {
        for kind in ["lava", "in_fire", "explosion", "player_explosion", "fall"] {
            assert!(harmless(&format!("minecraft:{kind}")));
        }
        for kind in ["drown", "generic", "mob_attack", "player_attack"] {
            assert!(!harmless(&format!("minecraft:{kind}")));
        }
    }

    #[test]
    fn smoke_stays_within_a_fifth_of_a_block_of_its_middle() {
        for seed in 0..500 {
            let [x, y, z] = scatter([0.0; 3], seed);
            assert!([x, y - 0.45, z].iter().all(|v| v.abs() <= 0.2));
            assert!(beside([0.0; 3], [x, y, z]));
        }
    }

    #[test]
    fn the_model_hangs_head_down_with_folded_wings() {
        let mut part = posed(true, 0.0, 0.0, 0.0);
        let body = part.get_child_mut("body").unwrap();
        assert_eq!(body.x_rot, PI);
        let right = body.get_child_mut(RIGHT[0]).unwrap().y_rot;
        let left = body.get_child_mut(LEFT[0]).unwrap().y_rot;
        assert!(right < 0.0 && right == -left);
    }
}
