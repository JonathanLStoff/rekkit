//! Glue for the wisp, the server's part; `wisp_look` is the client's.
//!
//! A living type on the phantom template, which flies without gravity. The template's goals are removed and its AI
//! step is paused, or its move control would turn and steer it: `think`, after each tick of the template, flies it
//! from waypoint to waypoint and zaps.

use crate::glue::entities::voice;
use crate::glue::net_effects;
use mod_api::*;
use rekkit_hooks::bridge;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use tc::aspects::aspect::Aspect;
use tc::warded_jar::ASPECT;

pub const WISP: &str = "thaumrust_3:wisp";
const ESSENCE: &str = "thaumrust_3:wisp_essence";
const ZAP: &str = "thaumrust_3:zap";

/// How far it finds a player and how far it zaps.
const RANGE: f64 = 16.0;
/// How far off a new waypoint is at most, on each axis.
const ROAM: f64 = 16.0;
/// A waypoint farther than this, squared, is given up.
const LOST: f64 = 3600.0;
const PUSH: f64 = 0.1;
/// There must be ground within so many blocks below a waypoint.
const GROUND: i32 = 11;
/// Ticks with its target in sight before a zap.
const CHARGE: i32 = 20;
/// Ticks it stays with who hurt it, and with a player it found itself.
const GRUDGE: i32 = 200;
const HUNT: i32 = 50;

static ESSENCE_KEY: OnceLock<ItemKey> = OnceLock::new();

/// Registers the wisp.
pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.entity_part(WISP, Wisp);
    let _ = ESSENCE_KEY.set(r.item_key(ESSENCE));
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn write(aspect: Aspect) -> Compound {
    [("Type".into(), Tag::Byte(aspect.id() as i8))].into()
}

/// None if `nbt` has no `Type`.
fn read(nbt: &Compound) -> Option<Aspect> {
    let id = match nbt.get(&"Type".into())? {
        Tag::Byte(id) => *id as u8,
        Tag::Short(id) => *id as u8,
        Tag::Int(id) => *id as u8,
        _ => return None,
    };
    Some(Aspect::from_id(id))
}

/// Synced: it is drawn in its colour. The entity's own data has it too, as `Type`.
pub(super) static TYPE: AttachmentType<Aspect> = AttachmentType {
    namespace: "thaumrust_3",
    name: "wisp",
    default: || Aspect::Flux,
    codec: Some(AttachmentCodec {
        encode: |aspect| Ok(write(*aspect)),
        decode: |nbt| read(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: true,
};

/// What it has in mind. The original does not save this either.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mind {
    target: Option<u32>,
    /// Ticks it stays with its target; one that attacks first then looks for the nearest player again.
    stays: i32,
    charge: i32,
    waypoint: Option<[f64; 3]>,
    /// Ticks until it pushes itself on.
    course: i32,
}

static MIND: AttachmentType<Mind> = AttachmentType {
    namespace: "thaumrust_3",
    name: "wisp_mind",
    default: Mind::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

/// What the hooks that cannot read the entity need of it.
#[derive(Clone, Copy, Debug)]
struct Known {
    aspect: Aspect,
    /// Whether the entity's own data has its `Type`.
    named: bool,
}

static KNOWN: Mutex<BTreeMap<u32, Known>> = Mutex::new(BTreeMap::new());
/// Who hit each wisp since its last tick, and with what: the damage hook cannot write the entity it is about.
static HITS: Mutex<BTreeMap<u32, [i32; 2]>> = Mutex::new(BTreeMap::new());

// The rules, without the game.

fn square(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

/// The yaw that looks along `way`.
fn yaw(way: [f64; 3]) -> f32 {
    -way[0].atan2(way[2]).to_degrees() as f32
}

/// The speed after a push toward what is `to` away.
fn pushed(v: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    let far = square(to, [0.0; 3]).sqrt();
    if far == 0.0 {
        return v;
    }
    [0, 1, 2].map(|i| v[i] + to[i] / far * PUSH)
}

/// The damage of a zap, by a draw of 0 to 1; None if it misses.
fn zap(target: [f64; 3], draw: f32) -> Option<f32> {
    let moves = target.iter().any(|v| v.abs() > 0.1);
    let (chance, damage) = if moves { (0.4, 3.0) } else { (0.66, 4.0) };
    (draw < chance).then_some(damage)
}

/// Whether it looks for the nearest player now. Its patience runs twice as fast while it has a target.
fn hunts(mind: &mut Mind, aspect: Aspect) -> bool {
    mind.stays -= 1;
    if !aspect.is_aggressive() {
        return false;
    }
    if mind.target.is_none() {
        return true;
    }
    mind.stays -= 1;
    mind.stays < 0
}

/// How many essences it leaves, by a draw of 0 to `looting`.
fn left(draw: i32) -> u32 {
    1 + draw as u32 / 2
}

/// The aspect of what it leaves; `draw` gives numbers from 0 to 63.
fn left_aspect(mut aspect: Aspect, mut draw: impl FnMut() -> u8) -> Aspect {
    while aspect == Aspect::Unknown {
        aspect = Aspect::from_id(draw());
    }
    aspect
}

fn is_fire(damage_type: &str) -> bool {
    let name = damage_type.strip_prefix("minecraft:");
    matches!(
        name.unwrap_or(damage_type),
        "in_fire"
            | "campfire"
            | "on_fire"
            | "lava"
            | "hot_floor"
            | "fireball"
            | "unattributed_fireball"
    )
}

// The server.

/// `entity_join_level`: takes the template's mind away and reads its aspect from its data.
pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.kind != WISP {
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
    let named = entity.nbt(host).as_ref().and_then(read);
    let aspect = named.or_else(|| TYPE.get_existing(host, holder).ok().flatten());
    let aspect = aspect.unwrap_or(Aspect::Flux);
    let _ = TYPE.set(host, holder, aspect);
    let named = named.is_some();
    lock(&KNOWN).insert(entity.id(), Known { aspect, named });
}

/// `entity_leave_level`.
pub fn gone(event: &EntityLeaveLevelEvent<'_>) {
    if event.kind == WISP {
        lock(&HITS).remove(&event.entity);
        lock(&KNOWN).remove(&event.entity);
    }
}

/// Keeps its aspect, also in the entity's own data. That reloads the entity, which forgets its hurt cooldown.
fn keep(host: &mut dyn ServerHost, entity: EntityRef, aspect: Aspect) {
    let _ = TYPE.set(host, Holder::Entity(entity.id()), aspect);
    let cooldown = entity.damage_cooldown_time(host);
    if entity.merge_nbt(host, write(aspect))
        && let Some(ticks) = cooldown
    {
        entity.set_damage_cooldown_time(host, ticks);
    }
    let named = true;
    lock(&KNOWN).insert(entity.id(), Known { aspect, named });
}

/// Makes a wisp of this aspect with its feet at `at`, which calls as it comes. None if the level would not have it.
pub fn spawn_wisp(
    host: &mut dyn ServerHost,
    level: LevelRef,
    aspect: Aspect,
    at: [f64; 3],
) -> Option<EntityRef> {
    let entity = level.spawn_mob(host, WISP, at, SpawnReason::Event)?;
    keep(host, entity, aspect);
    voice::call(host, level, entity, WISP);
    Some(entity)
}

/// `living_incoming_damage`: notes the hit for its next tick.
pub fn hurt(event: &LivingIncomingDamageEvent<'_>) {
    if event.kind == WISP {
        let by = [event.source.causing, event.source.direct];
        lock(&HITS).insert(event.entity as u32, by);
    }
}

/// `entity_invulnerability_check`: fire does nothing to a fire wisp.
pub fn shrugs_off(event: &mut EntityInvulnerabilityCheckEvent<'_>) {
    if event.kind == WISP && is_fire(event.source.damage_type) {
        let known = lock(&KNOWN).get(&(event.entity as u32)).copied();
        if known.is_some_and(|known| known.aspect == Aspect::Fire) {
            event.invulnerable = true;
        }
    }
}

/// One of its essences, or more: `custom_data` is `aspect`, as in a phial.
fn essence(aspect: Aspect, count: u32) -> Option<ItemStack> {
    let mut stack = ItemStack::new(*ESSENCE_KEY.get()?, count)?;
    let data = [(ASPECT.to_string(), aspect.key().to_string())].into();
    bridge::set_custom_data(&mut stack, &data, None);
    Some(stack)
}

/// The looting level of the player who killed it.
fn looting(host: &dyn ServerHost, killer: i32) -> u32 {
    let level = || {
        let killer = host.living(host.entity(u32::try_from(killer).ok()?)?)?;
        killer.player(host)?;
        killer.enchantment_level(host, EquipmentSlot::MainHand, "minecraft:looting")
    };
    level().unwrap_or(0)
}

/// `living_drops`: essence of its own aspect, and nothing of the template's.
pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != WISP {
        return;
    }
    event.drops.clear();
    let Some(entity) = host.entity(event.entity) else {
        log::error!("a dying wisp was not found: it leaves nothing");
        return;
    };
    let (Some(at), Some(level)) = (entity.position(host), entity.level(host)) else {
        return;
    };
    let held = TYPE.get_existing(host, Holder::Entity(entity.id()));
    let aspect = held.ok().flatten().unwrap_or(Aspect::Flux);
    let looting = looting(host, event.source.causing) as i32;
    let drawn = level.with_random(host, |random| {
        let aspect = left_aspect(aspect, || random.next_int_bound(64).unwrap_or(0) as u8);
        let count = left(random.next_int_bound(looting + 1).unwrap_or(0));
        let mut side = || f64::from(random.next_float()) * 0.2 - 0.1;
        (aspect, count, [side(), 0.2, side()])
    });
    let Some((aspect, count, toss)) = drawn else {
        return;
    };
    match essence(aspect, count) {
        Some(stack) => event.drops.push(ItemDrop::new(stack, at, toss, 10)),
        None => log::error!("a wisp's essence was not made"),
    }
}

struct Wisp;

#[mod_api::horizon_part]
impl EntityPart for Wisp {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        think(host, event.entity);
    }
}

fn think(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let hit = lock(&HITS).remove(&entity.id());
    if entity.is_alive(host) != Some(true) {
        return None;
    }
    let holder = Holder::Entity(entity.id());
    let aspect = TYPE.get(host, holder).ok()?;
    let known = lock(&KNOWN).get(&entity.id()).copied();
    if !known.is_some_and(|known| known.named) {
        keep(host, entity, aspect);
    }
    if aspect == Aspect::Fire && entity.fire_ticks(host).is_some_and(|ticks| ticks > 0) {
        entity.set_remaining_fire_ticks(host, 0);
    }
    let mob = host.mob(entity)?;
    if mob.no_ai(host) == Some(true) {
        return None;
    }
    if mob.ai_paused(host) != Some(true)
        && let Err(error) = mob.set_ai_paused(host, true)
    {
        log::warn!("a wisp still flies as its template does: {error:?}");
    }

    let level = entity.level(host)?;
    let at = entity.position(host)?;
    let mut mind = MIND.get(host, holder).ok()?;
    let v = fly(host, level, entity, at, &mut mind)?;

    if let Some(by) = hit.and_then(|by| attacker(host, by))
        && by != entity
    {
        mind.target = Some(by.id());
        mind.stays = GRUDGE;
    }
    let alive = |host: &dyn ServerHost, id| {
        host.entity(id)
            .filter(|found| found.is_alive(host) == Some(true))
    };
    let mut target = mind.target.and_then(|id| alive(host, id));
    mind.target = target.map(|target| target.id());
    if hunts(&mut mind, aspect) {
        target = prey(host, level, at);
        if target.is_some() {
            mind.stays = HUNT;
        }
    }
    mind.target = target.map(|target| target.id());

    let there = target.and_then(|target| target.position(host));
    let near = there.filter(|there| square(*there, at) < RANGE * RANGE);
    let mut sees = false;
    if let (Some(target), Some(there)) = (target, near) {
        entity.set_rotation(host, yaw([there[0] - at[0], 0.0, there[2] - at[2]]), 0.0);
        let own = host.living(entity)?;
        if own.has_line_of_sight(host, target) == Some(true) {
            sees = true;
            mind.charge += 1;
            if mind.charge == CHARGE {
                mind.charge = strike(host, level, entity, target, at)?;
            }
        }
    } else {
        entity.set_rotation(host, yaw(v), 0.0);
    }
    if !sees && mind.charge > 0 {
        mind.charge -= 1;
    }
    let _ = MIND.set(host, holder, mind);
    Some(())
}

/// Sends it on its way; its speed.
fn fly(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    at: [f64; 3],
    mind: &mut Mind,
) -> Option<[f64; 3]> {
    let v = entity.velocity(host)?;
    let kept = mind
        .waypoint
        .filter(|to| (1.0..=LOST).contains(&square(*to, at)));
    let to = match kept {
        Some(to) => to,
        None => level.with_random(host, |random| {
            at.map(|v| v + (f64::from(random.next_float()) * 2.0 - 1.0) * ROAM)
        })?,
    };
    mind.waypoint = Some(to);
    let due = mind.course <= 0;
    mind.course -= 1;
    if !due {
        return Some(v);
    }
    mind.course += level.with_random(host, |random| random.next_int_bound(5).unwrap_or(0) + 2)?;
    if !clear(host, level, entity, at, to) {
        mind.waypoint = None;
        return Some(v);
    }
    let v = pushed(v, [0, 1, 2].map(|i| to[i] - at[i]));
    entity.set_velocity(host, v);
    Some(v)
}

/// Whether it fits all the way from `at` to `to`, which is no liquid and not high over the ground.
fn clear(
    host: &dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    at: [f64; 3],
    to: [f64; 3],
) -> bool {
    let Some([low, high]) = entity.bounding_box(host) else {
        return false;
    };
    let far = square(at, to).sqrt();
    let steps = (1..).map(f64::from).take_while(|step| *step < far);
    for step in steps {
        let [x, y, z] = [0, 1, 2].map(|i| (to[i] - at[i]) / far * step);
        let room = [
            low[0] + x,
            low[1] + y,
            low[2] + z,
            high[0] + x,
            high[1] + y,
            high[2] + z,
        ];
        if level.has_collisions(host, room) != Some(false) {
            return false;
        }
    }
    let [x, y, z] = to.map(|v| v.floor() as i32);
    let block = |y| level.block(host, [x, y, z]).map(|block| block.id(host));
    let liquid = ["minecraft:water", "minecraft:lava"];
    if block(y).is_some_and(|id| liquid.contains(&id.as_str())) {
        return false;
    }
    let airs = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
    (0..GROUND).any(|down| block(y - down).is_some_and(|id| !airs.contains(&id.as_str())))
}

/// Who is behind a hit: the one who caused it, else what struck, if that lives.
fn attacker(host: &dyn ServerHost, by: [i32; 2]) -> Option<EntityRef> {
    by.into_iter().find_map(|id| {
        let entity = host.entity(u32::try_from(id).ok().filter(|id| *id != 0)?)?;
        host.living(entity).map(|_| entity)
    })
}

/// The nearest player it may attack. It sees one that sneaks only from nearer.
fn prey(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<EntityRef> {
    let seen = level
        .online_players(host)?
        .into_iter()
        .filter_map(|player| {
            let entity = player.entity();
            let safe = player.abilities(host)?.invulnerable || player.is_spectator(host)?;
            let part = if entity.is_crouching(host)? { 0.8 } else { 1.0 };
            let away = square(entity.position(host)?, at);
            let sees = !safe && entity.is_alive(host)? && away < (RANGE * part).powi(2);
            sees.then_some((away, entity))
        });
    seen.min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, entity)| entity)
}

/// Zaps `target`; what its charge starts from again.
fn strike(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    target: EntityRef,
    at: [f64; 3],
) -> Option<i32> {
    level.play_sound(host, ZAP, at, SoundSource::Hostile, 1.0, 1.1);
    net_effects::wisp_zap(host, entity, target);
    let (draw, rest) = level.with_random(host, |random| {
        let draw = random.next_float();
        (draw, random.next_int_bound(20).unwrap_or(0))
    })?;
    if let Some(damage) = zap(target.velocity(host).unwrap_or_default(), draw) {
        let own = Some(entity);
        target.hurt(host, "minecraft:mob_attack", damage, own, own);
    }
    Some(rest - 20)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_aspect_is_saved_as_the_originals_id() {
        for aspect in Aspect::ALL {
            assert_eq!(read(&write(*aspect)), Some(*aspect));
        }
        assert_eq!(
            write(Aspect::Cold).get(&"Type".into()),
            Some(&Tag::Byte(23))
        );
        assert_eq!(read(&Compound::default()), None);
    }

    #[test]
    fn a_still_target_is_hit_more_often_and_harder() {
        // Standing on the ground is still: gravity alone is under the limit.
        let still = [0.0, -0.0784, 0.0];
        let moves = [0.0, 0.0, -0.2];
        assert_eq!(zap(still, 0.65), Some(4.0));
        assert_eq!(zap(still, 0.67), None);
        assert_eq!(zap(moves, 0.39), Some(3.0));
        assert_eq!(zap(moves, 0.41), None);
    }

    #[test]
    fn only_some_aspects_attack_first() {
        let attacks = |aspect| hunts(&mut Mind::default(), aspect);
        assert!(attacks(Aspect::Flux) && attacks(Aspect::Fire) && attacks(Aspect::Cold));
        assert!(!attacks(Aspect::Wind) && !attacks(Aspect::Water));
    }

    #[test]
    fn it_keeps_its_target_until_its_patience_ends() {
        let ticks = |aspect, stays| {
            let mut mind = Mind {
                target: Some(1),
                stays,
                ..Mind::default()
            };
            (1..1000).find(|_| hunts(&mut mind, aspect))
        };
        assert_eq!(ticks(Aspect::Flux, HUNT), Some(26));
        assert_eq!(ticks(Aspect::Flux, GRUDGE), Some(101));
        assert_eq!(ticks(Aspect::Water, GRUDGE), None);
    }

    #[test]
    fn it_leaves_one_essence_and_more_with_looting() {
        assert_eq!([0, 1, 2, 3].map(left), [1, 1, 2, 2]);
    }

    #[test]
    fn what_it_leaves_always_has_an_aspect() {
        assert_eq!(left_aspect(Aspect::Water, || 6), Aspect::Water);
        let mut draws = [63, 63, 6].into_iter();
        let drawn = left_aspect(Aspect::Unknown, || draws.next().unwrap_or(0));
        assert_eq!(drawn, Aspect::Fire);
    }

    #[test]
    fn a_push_is_a_tenth_of_a_block_toward_the_waypoint() {
        let v = pushed([0.0, 0.05, 0.0], [3.0, 0.0, 4.0]);
        let expected = [0.06, 0.05, 0.08];
        assert!(square(v, expected) < 1e-12, "{v:?}");
        assert_eq!(pushed([0.1; 3], [0.0; 3]), [0.1; 3]);
    }

    #[test]
    fn it_looks_along_its_way() {
        assert_eq!(yaw([0.0, 0.0, 1.0]), 0.0);
        assert_eq!(yaw([-1.0, 5.0, 0.0]), 90.0);
    }

    #[test]
    fn fire_is_fire_and_nothing_else() {
        assert!(is_fire("minecraft:in_fire") && is_fire("minecraft:lava"));
        assert!(!is_fire("minecraft:mob_attack") && !is_fire("minecraft:explosion"));
    }
}
