//! A block in flight: the `gravrust_gun:block` entity.
//!
//! It is the block while it is out of the world: it carries its state, which `block_look`
//! shows, and its block entity's data, which stays on the server. `take_block` makes one, its tick
//! moves it and sets it down again.

use crate::block_look;
use crate::crossing;
use crate::held::holding;
use crate::logging::{first_time, place};
use crate::replaced;
use crate::settings::{BlockMode, settings};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const PATH: &str = "block";
pub const KIND: &str = "gravrust_gun:block";

const SIZE: f64 = 0.925;
/// From its feet to its middle, by which it chooses its cell.
const MIDDLE: f64 = 0.4625;
/// The original's tracking range of 160 blocks.
const TRACKING_CHUNKS: i32 = 10;
const UPDATE_INTERVAL: i32 = 5;

const GRAVITY: f64 = 0.04;
const DRAG: f64 = 0.98;
/// What is left of its way across when it tries to land.
const LANDING_SLOWDOWN: f64 = 0.7;
/// The ticks a block in flight whose block is not known is kept, in the hope that it will be.
const GIVE_UP: u32 = 5 * 60 * 20;
/// Below this it is gone for good.
const LOWEST: f64 = -500.0;
/// The age a block pulled from a distance is kept at, so that it neither falls nor lands.
pub const PULLED_AGE: i32 = -2;
/// Less than this off the way asked for is rounding, not a collision.
const TOUCH: f64 = 1.0e-5;

/// What only the server knows of it.
#[derive(Clone, Debug, Default, PartialEq, Wire)]
struct Flying {
    /// Not saved: after a reload it starts at 0 again.
    age: i32,
    /// Whether something stopped it on its last move. Not saved either.
    stopped: bool,
    /// The data of its block entity, for as long as it is not back in the world.
    block_entity: Option<Compound>,
    /// A copy made in another level, while the one it was made from is still there too.
    copy: bool,
}

/// All that a block in flight takes along to another level.
#[derive(Clone, Debug, Default)]
pub struct Cargo {
    state: Compound,
    flying: Flying,
}

/// What a block in flight carries, in memory too.
#[derive(Clone, Debug, Default)]
struct Kept {
    /// The entity's id, which stays the same when it is moved to another level.
    id: u32,
    cargo: Cargo,
}

/// A second copy of what each block in flight carries. The engine drops the attachments of one that
/// a command moves to another level, for it is no longer found in the level it left: that must not
/// cost a player what is in it.
#[derive(Debug, Default)]
struct Carrying {
    /// By UUID.
    kept: HashMap<u128, Kept>,
    /// For how many ticks the block an entity, by id, carries was not known.
    unknown: HashMap<u32, u32>,
}

impl Carrying {
    fn keep(&mut self, uuid: u128, id: u32, cargo: Cargo) {
        self.kept.insert(uuid, Kept { id, cargo });
    }

    fn uuid_of(&self, uuid: Option<u128>, id: u32) -> Option<u128> {
        uuid.filter(|uuid| self.kept.contains_key(uuid))
            .or_else(|| {
                let mut kept = self.kept.iter();
                kept.find(|(_, kept)| kept.id == id).map(|(&uuid, _)| uuid)
            })
    }

    fn of(&self, uuid: Option<u128>, id: u32) -> Option<&Cargo> {
        let uuid = self.uuid_of(uuid, id)?;
        self.kept.get(&uuid).map(|kept| &kept.cargo)
    }

    fn change<R>(
        &mut self,
        uuid: Option<u128>,
        id: u32,
        change: impl FnOnce(&mut Flying) -> R,
    ) -> Option<R> {
        let uuid = self.uuid_of(uuid, id)?;
        let kept = self.kept.get_mut(&uuid)?;
        Some(change(&mut kept.cargo.flying))
    }

    fn forget(&mut self, uuid: Option<u128>, id: u32) {
        if let Some(uuid) = self.uuid_of(uuid, id) {
            self.kept.remove(&uuid);
        }
        self.unknown.remove(&id);
    }

    /// What `id` carries is a block there is.
    fn known(&mut self, id: u32) {
        self.unknown.remove(&id);
    }

    /// For how many ticks the block of `id` was not known.
    fn missed(&self, id: u32) -> u32 {
        self.unknown.get(&id).copied().unwrap_or(0)
    }

    /// `id` takes the place of one whose block was not known for `ticks`: the count goes on.
    fn go_on_missing(&mut self, id: u32, ticks: u32) {
        if ticks > 0 {
            self.unknown.insert(id, ticks);
        }
    }

    /// One more tick in which the block of `id` is not known: how many there were.
    fn miss(&mut self, id: u32) -> u32 {
        let ticks = self.unknown.entry(id).or_default();
        *ticks += 1;
        *ticks
    }
}

fn carrying() -> MutexGuard<'static, Carrying> {
    static CARRYING: OnceLock<Mutex<Carrying>> = OnceLock::new();
    CARRYING
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

pub fn server_stopped() {
    *carrying() = Carrying::default();
}

/// What `entity`'s attachments say it carries; None when they say nothing.
fn attached(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Cargo> {
    let holder = Holder::Entity(entity.id());
    let read = BLOCK_STATE.get(host, holder).and_then(|state| {
        let flying = FLYING.get(host, holder)?;
        Ok(Cargo { state, flying })
    });
    match read {
        // Without a state it is nothing.
        Ok(cargo) => name(&cargo.state).is_some().then_some(cargo),
        Err(error) => {
            log::debug!(
                "the attachments of {KIND} {} were not read: {error:?}",
                entity.id()
            );
            None
        }
    }
}

/// As `cargo`, and keeps the two copies of it alike.
fn keep_cargo(host: &mut dyn ServerHost, entity: EntityRef, uuid: Option<u128>) -> Option<Cargo> {
    if let Some(cargo) = attached(host, entity) {
        if let Some(uuid) = uuid {
            carrying().keep(uuid, entity.id(), cargo.clone());
        }
        return Some(cargo);
    }
    // Its own statement: the lock must be free again before the game is asked anything.
    let kept = carrying().of(uuid, entity.id()).cloned();
    let cargo = kept?;
    let holder = Holder::Entity(entity.id());
    // The contents first: with a state alone it would land empty.
    let back = FLYING
        .set(host, holder, cargo.flying.clone())
        .and_then(|()| BLOCK_STATE.set(host, holder, cargo.state.clone()));
    match back {
        // The engine may drop them again each tick, for as long as the level left lists it.
        Ok(()) => {
            if first_time("given back", uuid.unwrap_or(entity.id().into())) {
                log::info!(
                    "{KIND} {} had lost what it carries: given back",
                    entity.id()
                );
            }
        }
        Err(error) => log::debug!(
            "{KIND} {} is known from memory only: {error:?}",
            entity.id()
        ),
    }
    Some(cargo)
}

/// Changes what a block in flight knows of its flight, in both copies.
fn change_flight<R>(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    uuid: Option<u128>,
    change: impl Fn(&mut Flying) -> R,
) -> Option<R> {
    let kept = carrying().change(uuid, entity.id(), &change);
    match FlyingBlock::edit_state(host, entity, |_, flying| change(flying)) {
        Ok(result) => Some(result),
        Err(error) => {
            log::debug!("{KIND} {} is changed in memory only: {error}", entity.id());
            kept
        }
    }
}

/// Removes a block in flight that is not to come back: what it carried is somewhere else, or gone.
pub fn discard(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let uuid = entity.uuid(host);
    let gone = entity.discard(host);
    if gone {
        carrying().forget(uuid, entity.id());
    }
    gone
}

static FLYING: AttachmentType<Flying> = AttachmentType {
    namespace: "gravrust_gun",
    name: "flying_block",
    default: Flying::default,
    codec: Some(AttachmentCodec {
        encode: |flying| {
            let mut saved = Compound::new();
            if let Some(data) = &flying.block_entity {
                saved.insert("tileEntity".into(), Tag::Compound(data.clone()));
            }
            if flying.copy {
                saved.insert("copy".into(), Tag::Byte(1));
            }
            Ok(saved)
        },
        decode: |saved| {
            let block_entity = match saved.get(&"tileEntity".into()) {
                Some(Tag::Compound(data)) => Some(data.clone()),
                None => None,
                _ => return Err(AttachmentError::Decode),
            };
            Ok(Flying {
                block_entity,
                copy: saved.contains_key(&"copy".into()),
                ..Flying::default()
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// The block state it carries, as a structure file has it: `Name`, and `Properties` if the
/// block has any. Empty until it is set. The client is sent it too, for a renderer once the engine
/// asks one of a declared entity.
pub static BLOCK_STATE: AttachmentType<Compound> = AttachmentType {
    namespace: "gravrust_gun",
    name: "block_state",
    default: Compound::new,
    codec: Some(AttachmentCodec {
        encode: |state| Ok(state.clone()),
        decode: |saved| Ok(saved.clone()),
    }),
    copy_on_death: false,
    sync: true,
};

struct FlyingBlock;

impl EntityPartState for FlyingBlock {
    type Data = Flying;
    const DATA: &'static AttachmentType<Flying> = &FLYING;
}

#[mod_api::horizon_part]
impl EntityPart for FlyingBlock {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    if let Err(error) = r.declare_general_entity(
        PATH,
        GeneralEntityCategory::Misc,
        SIZE,
        SIZE,
        GeneralSavePolicy::Save,
        true,
        TRACKING_CHUNKS,
        UPDATE_INTERVAL,
        1,
        &[],
    ) {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    if let Err(error) = r.set_general_entity_pickable(PATH, true) {
        log::error!("{KIND} cannot be aimed at: {error:?}");
    }
    if let Err(error) = r.set_general_entity_collidable(PATH, true) {
        log::error!("{KIND} is not solid: {error:?}");
    }
    if let Err(error) = r.entity_part_with_state(KIND, FlyingBlock) {
        log::error!("{error}");
    }
}

/// Takes the block at `pos` out of the world and gives it back as an entity, with its state
/// and all its block entity holds. Which blocks may be taken is the caller's to say.
///
/// All or nothing: with None the block is where it was, as it was.
pub fn take_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<EntityRef> {
    let state = level.block_state(&*host, pos)?;
    let saved = host.block_state_nbt(state)?;
    if is_air(&saved) {
        return None;
    }
    let left_behind = host.block_state_id(left_behind(&saved))?;
    let block_entity = match host.block_entity(level, pos) {
        // One that cannot be read must not be lost: then the block stays.
        Some(entity) => Some(entity.data(&*host)?),
        None => None,
    };
    let feet = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    let original = block_entity.clone();
    let entity = host.transaction(|host, _| {
        let spawn = EntitySpawn::new(SpawnBody::General);
        let entity = level.spawn_entity(host, KIND, feet, &spawn).ok_or(())?;
        let holder = Holder::Entity(entity.id());
        let had_data = block_entity.is_some();
        let flying = Flying {
            block_entity,
            ..Flying::default()
        };
        let taken = BLOCK_STATE.set(host, holder, as_taken(saved)).is_ok()
            && FLYING.set(host, holder, flying).is_ok()
            // First, or the block would spill what the entity already carries.
            && (!had_data || level.remove_block_entity(host, pos))
            && level.set_block(host, pos, left_behind, update()) == Ok(true);
        if taken {
            Ok(entity)
        } else {
            entity.discard(host);
            Err(())
        }
    });
    let entity = entity.ok()?;
    if entity.position(&*host).is_some() {
        block_look::in_flight(entity, level);
        return Some(entity);
    }
    // Another mod kept it out of the world, which only shows now.
    if first_time("not let in", place(pos)) {
        log::warn!("{KIND} was not let in at {pos:?}: the block is put back");
    }
    if level.set_block(host, pos, state, update()) == Ok(true)
        && let Some(data) = original
    {
        put_back(host, level, pos, &data);
    }
    None
}

/// What the block in flight `entity` carries; None when nothing is known of it.
pub fn cargo(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Cargo> {
    let uuid = entity.uuid(host);
    attached(host, entity).or_else(|| carrying().of(uuid, entity.id()).cloned())
}

/// Makes a copy of a block in flight in `level`, the one in place, its middle at `at`. It is
/// marked as one until `confirm`.
pub fn spawn_copy(
    host: &mut dyn ServerHost,
    level: LevelRef,
    [x, y, z]: [f64; 3],
    cargo: Cargo,
) -> Option<EntityRef> {
    let flying = Flying {
        copy: true,
        ..cargo.flying
    };
    let copy = host.transaction(|host, _| {
        let spawn = EntitySpawn::new(SpawnBody::General);
        let copy = level
            .spawn_entity(host, KIND, [x, y - MIDDLE, z], &spawn)
            .ok_or(())?;
        let holder = Holder::Entity(copy.id());
        if BLOCK_STATE.set(host, holder, cargo.state).is_ok()
            && FLYING.set(host, holder, flying).is_ok()
        {
            Ok(copy)
        } else {
            copy.discard(host);
            Err(())
        }
    });
    // Another mod may have kept it out of the world, which only shows now.
    let copy = copy.ok().filter(|copy| copy.position(&*host).is_some())?;
    block_look::in_flight(copy, level);
    Some(copy)
}

/// Replaces the block in flight `entity` by one like it in the same `level`, the one in place, its
/// middle at `at`. All or nothing: with None it is where it was.
///
/// The engine says it teleports a declared entity within its level, but leaves it where it is.
pub fn bring(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    at: [f64; 3],
) -> Option<EntityRef> {
    let cargo = cargo(host, entity)?;
    let copy = spawn_copy(host, level, at, cargo)?;
    let missed = carrying().missed(entity.id());
    if confirm(host, copy) && discard(host, entity) {
        carrying().go_on_missing(copy.id(), missed);
        return Some(copy);
    }
    copy.discard(host);
    None
}

/// Makes the copy `entity` a block in flight like any other. False when it carries nothing.
pub fn confirm(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    cargo(host, entity).is_some()
        && FlyingBlock::edit_state(host, entity, |_, flying| flying.copy = false).is_ok()
}

/// Sets how old a block in flight is: from below 0 it does not fall or land until it is past
/// 0 again. False when `entity` is not one.
pub fn set_age(host: &mut dyn ServerHost, entity: EntityRef, age: i32) -> bool {
    is_flying_block(&*host, entity)
        && FlyingBlock::edit_state(host, entity, |_, flying| flying.age = age).is_ok()
}

/// Whether `entity` is a block in flight that the ground, a wall or a ceiling stopped on its
/// last move. The engine does not tell this of things that are not living.
pub fn ran_into_something(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    is_flying_block(&*host, entity)
        && FLYING
            .get(host, Holder::Entity(entity.id()))
            .is_ok_and(|flying| flying.stopped)
}

/// Whether `entity` is a block in flight.
pub fn is_flying_block(host: &dyn Host, entity: EntityRef) -> bool {
    entity.kind(host).is_some_and(|kind| kind.id(host) == KIND)
}

fn update() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

fn name(state: &Compound) -> Option<String> {
    text(state, "Name")
}

fn text(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key.into())? {
        Tag::String(value) => value.to_string().ok(),
        _ => None,
    }
}

fn property(state: &Compound, key: &str) -> Option<String> {
    match state.get(&"Properties".into())? {
        Tag::Compound(properties) => text(properties, key),
        _ => None,
    }
}

fn is_air(state: &Compound) -> bool {
    matches!(
        name(state).as_deref(),
        None | Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
    )
}

/// What stands in its place once the block is taken.
fn left_behind(state: &Compound) -> &'static str {
    if property(state, "waterlogged").as_deref() == Some("true") {
        "minecraft:water"
    } else {
        "minecraft:air"
    }
}

/// The state a block has once it is alone: dry, and half of a double chest is a whole one.
fn as_taken(mut state: Compound) -> Compound {
    // Slabs have a `type` as well, but never these.
    let half = matches!(property(&state, "type").as_deref(), Some("left" | "right"));
    let wet = property(&state, "waterlogged").is_some();
    if let Some(Tag::Compound(properties)) = state.get(&"Properties".into()) {
        let mut properties = properties.clone();
        if half {
            properties.insert("type".into(), Tag::String("single".into()));
        }
        if wet {
            properties.insert("waterlogged".into(), Tag::String("false".into()));
        }
        state.insert("Properties".into(), Tag::Compound(properties));
    }
    state
}

/// Where the block is in its flight, after its move and before it lands.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    velocity: [f64; 3],
    /// Something was in its way.
    stopped: bool,
    lands: bool,
}

/// One tick's numbers: `asked` is its velocity, `moved` how far it got by it, `free` whether
/// nobody holds it and it is old enough to fall.
fn step(asked: [f64; 3], moved: [f64; 3], free: bool, mode: BlockMode) -> Step {
    let stopped: [bool; 3] = std::array::from_fn(|i| (asked[i] - moved[i]).abs() > TOUCH);
    let mut velocity: [f64; 3] = std::array::from_fn(|i| if stopped[i] { 0.0 } else { asked[i] });
    let mut lands = false;
    if free {
        velocity[1] -= GRAVITY;
        lands = match mode {
            BlockMode::Falls => stopped[1] && asked[1] < 0.0,
            BlockMode::Snaps => stopped.contains(&true),
            BlockMode::Floats => true,
        };
        if lands {
            velocity[0] *= LANDING_SLOWDOWN;
            velocity[2] *= LANDING_SLOWDOWN;
        }
    }
    Step {
        velocity: velocity.map(|v| v * DRAG),
        stopped: stopped.contains(&true),
        lands,
    }
}

/// What becomes of a block that lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Landing {
    /// A piston is moving through its cell: it tries again.
    Wait,
    Place,
    Drop,
}

/// `there` is the block in its cell, none outside the world's height.
fn landing(block: &str, there: Option<&str>, replaceable: bool, survives: bool) -> Landing {
    match there {
        Some("minecraft:moving_piston") => Landing::Wait,
        Some(there) if there != block && replaceable && survives => Landing::Place,
        _ => Landing::Drop,
    }
}

fn is_portal(block: &str) -> bool {
    matches!(
        block,
        "minecraft:nether_portal" | "minecraft:end_portal" | "minecraft:end_gateway"
    )
}

/// How far around a portal a block looks for a place: past the rim of the End's exit portal.
const PORTAL_REACH: i32 = 4;

/// What a cell next to a portal is good for, the best last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Room {
    /// The block cannot stand there, but its item can lie there.
    Item,
    /// The block can stand there, with nothing under it.
    Air,
    Ground,
}

/// The cells around `pos`, the nearest first.
fn around(pos: [i32; 3]) -> Vec<[i32; 3]> {
    let mut offsets = Vec::new();
    for y in -1..=PORTAL_REACH {
        for x in -PORTAL_REACH..=PORTAL_REACH {
            for z in -PORTAL_REACH..=PORTAL_REACH {
                offsets.push([x, y, z]);
            }
        }
    }
    offsets.retain(|offset| *offset != [0; 3]);
    offsets.sort_by_key(|[x, y, z]| x * x + y * y + z * z);
    let cell = |offset: [i32; 3]| std::array::from_fn(|i| pos[i].saturating_add(offset[i]));
    offsets.into_iter().map(cell).collect()
}

/// The nearest of the best of `cells`, and what it is good for.
fn best_room(
    cells: Vec<[i32; 3]>,
    mut room: impl FnMut([i32; 3]) -> Option<Room>,
) -> Option<([i32; 3], Room)> {
    let mut best: Option<([i32; 3], Room)> = None;
    for cell in cells {
        let found = room(cell);
        if found == Some(Room::Ground) {
            return Some((cell, Room::Ground));
        }
        if let Some(found) = found
            && best.is_none_or(|(_, best)| found > best)
        {
            best = Some((cell, found));
        }
    }
    best
}

/// The middle of a block in flight whose feet are at `feet`.
pub fn middle(feet: [f64; 3]) -> [f64; 3] {
    [feet[0], feet[1] + MIDDLE, feet[2]]
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let uuid = entity.uuid(host);
    if let Some(uuid) = uuid.filter(|&uuid| replaced::contains(uuid)) {
        if discard(host, entity) {
            log::info!("{KIND} {uuid:x} removed: its copy in another level replaced it");
            replaced::removed(uuid);
        }
        return;
    }
    if let Some(level) = entity.level(&*host) {
        block_look::in_flight(entity, level);
    }
    if uuid.is_some_and(crossing::frozen) {
        return;
    }
    let (Some(level), Some(feet)) = (entity.level(&*host), entity.position(&*host)) else {
        return;
    };
    let cargo = keep_cargo(host, entity, uuid);
    let state = cargo
        .as_ref()
        .and_then(|cargo| host.block_state_from_nbt(&cargo.state));
    let (Some(cargo), Some(state)) = (cargo.as_ref(), state) else {
        unknown_block(host, level, entity, cargo, middle(feet));
        return;
    };
    carrying().known(entity.id());
    let stray = cargo.flying.copy && !uuid.is_some_and(crossing::involves);
    if stray {
        if discard(host, entity) {
            log::info!("{KIND} at {feet:?} removed: a copy, and the one it was made from stayed");
        }
        return;
    }
    if middle(feet)[1] < LOWEST {
        if discard(host, entity) {
            log::info!("{KIND} at {feet:?} removed: it fell out of the world");
        }
        return;
    }
    let before = change_flight(host, entity, uuid, |flying| {
        flying.age = flying.age.saturating_add(1);
        (flying.age, flying.stopped)
    });
    let Some((age, was_stopped)) = before else {
        // Nothing is lost by waiting for the next tick.
        return;
    };

    let asked = entity.velocity(&*host).unwrap_or_default();
    // Not moved at all, it touched nothing either.
    let moved = entity
        .displace(host, asked, MoveCause::SelfMovement)
        .unwrap_or(asked);
    let held = uuid.is_some_and(|uuid| holding().is_held(uuid));
    let step = step(asked, moved, !held && age > 0, settings().block_mode);
    entity.set_velocity(host, step.velocity);
    if step.stopped != was_stopped {
        change_flight(host, entity, uuid, |flying| flying.stopped = step.stopped);
    }
    if step.lands
        && let Some(feet) = entity.position(&*host)
    {
        land(host, level, entity, cargo, state, middle(feet));
    }
}

/// `entity` stays where it is while its block is not known: that may pass. After `GIVE_UP` ticks it
/// goes, and what was in it is thrown out as far as that is known.
fn unknown_block(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    cargo: Option<Cargo>,
    at: [f64; 3],
) {
    let ticks = carrying().miss(entity.id());
    let block = cargo.as_ref().and_then(|cargo| name(&cargo.state));
    let block = block.as_deref().unwrap_or("nothing that can be read");
    if ticks == 1 {
        log::warn!("{KIND} at {at:?} carries {block}: it waits there");
    }
    if ticks < GIVE_UP || !discard(host, entity) {
        return;
    }
    log::warn!("{KIND} at {at:?} removed: for {ticks} ticks it carried {block}");
    if let Some(data) = cargo.and_then(|cargo| cargo.flying.block_entity) {
        spill(host, level, &data, at);
    }
}

/// The name of the block at `pos` and whether another may take its place.
fn cell(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> (Option<String>, bool) {
    let name = level.block(host, pos).map(|key| key.id(host).to_string());
    let state = level.block_state(host, pos);
    let replaceable = state.and_then(|state| host.block_states().replaceable(state));
    (name, replaceable == Some(true))
}

/// What becomes of `block` in the cell `pos`.
fn landing_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    block: &str,
    state: BlockState,
) -> Landing {
    let (there, replaceable) = cell(host, level, pos);
    let survives = level.can_survive(host, pos, state) == Ok(true);
    landing(block, there.as_deref(), replaceable, survives)
}

/// Where a block that came down inside the portal at `pos` goes instead: it cannot stand in a
/// portal, and its items would be sent off to the other side at once.
fn beside_portal(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    block: &str,
    state: BlockState,
) -> Option<([i32; 3], Room)> {
    best_room(around(pos), |at| {
        let (_, free) = cell(host, level, at);
        if !free {
            return None;
        }
        let (under, under_free) = cell(host, level, [at[0], at[1] - 1, at[2]]);
        // On top of one it would cover it, and an item would fall in.
        if under.as_deref().is_some_and(is_portal) {
            return None;
        }
        Some(match landing_at(host, level, at, block, state) {
            Landing::Place if under.is_some() && !under_free => Room::Ground,
            Landing::Place => Room::Air,
            _ => Room::Item,
        })
    })
}

/// Sets the block down in the cell of `at`, or drops it and what it holds there. Inside a portal
/// that is done beside it, and with no room there it stays in flight.
fn land(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    cargo: &Cargo,
    state: BlockState,
    at: [f64; 3],
) {
    let mut at = at;
    let mut pos = at.map(|c| c.floor() as i32);
    let block = name(&cargo.state).unwrap_or_default();
    let mut landing = landing_at(&*host, level, pos, &block, state);
    let mut portal = None;
    if cell(&*host, level, pos).0.as_deref().is_some_and(is_portal) {
        let Some((beside, room)) = beside_portal(&*host, level, pos, &block, state) else {
            return;
        };
        portal = Some(pos);
        pos = beside;
        at = beside.map(|c| f64::from(c) + 0.5);
        landing = match room {
            Room::Item => Landing::Drop,
            Room::Air | Room::Ground => Landing::Place,
        };
    }
    if landing == Landing::Wait {
        return;
    }
    // The entity out of the world first, so nothing is there twice.
    if !discard(host, entity) {
        if first_time("does not land", place(pos)) {
            log::warn!("{KIND} at {at:?} could not be removed: it does not land yet");
        }
        return;
    }
    if let Some(portal) = portal {
        log::info!("{block} came down in the portal at {portal:?}: it goes to {pos:?}");
    }
    let placed =
        landing == Landing::Place && level.set_block(host, pos, state, update()) == Ok(true);
    log::debug!("{block} came down at {pos:?}, set down: {placed}");
    if !placed {
        log::info!("{block} could not be set down at {pos:?}: it is dropped");
        drop_item(host, level, &block, at);
    }
    if let Some(data) = &cargo.flying.block_entity
        && !(placed && put_back(host, level, pos, data))
    {
        spill(host, level, data, at);
    }
}

/// Gives the block just set down its data. False when it did not take it.
fn put_back(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], data: &Compound) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        log::warn!("the block set down at {pos:?} keeps no data any more");
        return false;
    };
    match entity.replace_data(host, data.clone()) {
        Ok(true) => true,
        // Nothing to change, or it does not take data at all.
        Ok(false) => entity.data(&*host).as_ref() == Some(data),
        Err(error) => {
            log::error!("the block set down at {pos:?} lost its data: {error:?}");
            false
        }
    }
}

fn drop_item(host: &mut dyn ServerHost, level: LevelRef, block: &str, [x, y, z]: [f64; 3]) {
    let key = Identifier::parse(block)
        .ok()
        .and_then(|id| host.item_key(&id));
    // A block without an item drops nothing.
    if let Some(stack) = key.and_then(|key| ItemStack::new(key, 1))
        && let Err(error) = level.spawn_item(host, x, y, z, stack, 10)
    {
        log::error!("{block} not dropped at {:?}: {error:?}", [x, y, z]);
    }
}

/// Throws out what the block entity data `data` holds, in lots.
fn spill(host: &mut dyn ServerHost, level: LevelRef, data: &Compound, at: [f64; 3]) {
    for stack in contents(host, level, data, at) {
        let count = stack.count();
        // Drawn before anything spawns: a spawn draws from the same random.
        let throws = level
            .with_random(host, |random| {
                let from = [(); 3].map(|()| f64::from(random.next_float() * 0.8 + 0.1));
                let lots = lots(count, || random.next_int_bound(21).unwrap_or(0) as u32);
                lots.into_iter()
                    .map(|lot| {
                        let push = [(); 3].map(|()| random.next_gaussian() * 0.05);
                        (lot, from, [push[0], push[1] + 0.2, push[2]])
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| vec![(count, [0.5; 3], [0.0, 0.2, 0.0])]);
        for (lot, from, push) in throws {
            let mut stack = stack.clone();
            if let Err(error) = stack.set_count(lot) {
                log::error!("a lot of {lot} was not spilled at {at:?}: {error:?}");
                continue;
            }
            let [x, y, z] = std::array::from_fn(|i| at[i] + from[i]);
            let spawned = level.spawn_item_with_motion(host, x, y, z, stack, push, 0);
            if !matches!(spawned, Ok(Some(_))) {
                log::error!("a stack was not spilled at {at:?}");
            }
        }
    }
}

/// A stack of `count` in lots of 10 to 30, the last one what is left; `roll` gives 0 to 20.
fn lots(count: u32, mut roll: impl FnMut() -> u32) -> Vec<u32> {
    let mut left = count;
    let mut lots = Vec::new();
    while left > 0 {
        let lot = (roll() + 10).min(left);
        left -= lot;
        lots.push(lot);
    }
    lots
}

/// The stacks in the block entity data `data`; loot not rolled yet is rolled now.
fn contents(
    host: &mut dyn ServerHost,
    level: LevelRef,
    data: &Compound,
    at: [f64; 3],
) -> Vec<ItemStack> {
    if let Some(table) = unrolled(data) {
        let rolled = level.roll_loot(host, &table, at, None, None);
        return rolled.ok().flatten().unwrap_or_else(|| {
            log::warn!("no loot table {table} for the block that came down at {at:?}");
            Vec::new()
        });
    }
    saved_items(data)
        .filter_map(|item| {
            let stack = read_stack(host, item);
            if stack.is_none() {
                log::warn!("an item that no longer exists was not spilled at {at:?}");
            }
            stack
        })
        .collect()
}

/// The loot table a container is still to be filled from.
fn unrolled(data: &Compound) -> Option<String> {
    if data.get(&"Items".into()).is_some() {
        return None;
    }
    text(data, "LootTable")
}

fn saved_items(data: &Compound) -> impl Iterator<Item = &Compound> {
    let items = match data.get(&"Items".into()) {
        Some(Tag::List(items)) => items.as_slice(),
        _ => &[],
    };
    items.iter().filter_map(|item| match item {
        Tag::Compound(item) => Some(item),
        _ => None,
    })
}

fn saved_count(item: &Compound) -> u32 {
    match item.get(&"count".into()) {
        Some(Tag::Int(count)) => u32::try_from(*count).unwrap_or(0),
        Some(Tag::Byte(count)) => u32::try_from(*count).unwrap_or(0),
        _ => 1,
    }
}

fn read_stack(host: &dyn ServerHost, item: &Compound) -> Option<ItemStack> {
    let id = Identifier::parse(&text(item, "id")?).ok()?;
    let mut stack = ItemStack::new(host.item_key(&id)?, saved_count(item))?;
    if let Some(Tag::Compound(components)) = item.get(&"components".into())
        && let Err(error) = stack.set_components(components.clone())
    {
        log::error!("the components of a spilled {id:?} were lost: {error:?}");
    }
    Some(stack)
}

/// The block state `entity` carries, as a structure file has it; None when it is not known.
pub fn carried_state(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Compound> {
    cargo(host, entity).map(|cargo| cargo.state)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHEST: &str = "minecraft:chest";

    fn compound<const N: usize>(entries: [(&str, Tag); N]) -> Compound {
        entries
            .into_iter()
            .map(|(key, tag)| (key.into(), tag))
            .collect()
    }

    fn state(name: &str, properties: &[(&str, &str)]) -> Compound {
        let mut state = compound([("Name", Tag::String(name.into()))]);
        if !properties.is_empty() {
            let properties = properties
                .iter()
                .map(|&(key, value)| (key.into(), Tag::String(value.into())))
                .collect();
            state.insert("Properties".into(), Tag::Compound(properties));
        }
        state
    }

    fn close(actual: [f64; 3], expected: [f64; 3]) {
        for (a, e) in actual.into_iter().zip(expected) {
            assert!((a - e).abs() < 1.0e-9, "{actual:?} is not {expected:?}");
        }
    }

    #[test]
    fn falls_by_gravity_then_drag() {
        let first = step([0.0; 3], [0.0; 3], true, BlockMode::Falls);
        close(first.velocity, [0.0, -0.0392, 0.0]);
        assert!(!first.lands);
        let second = step(first.velocity, first.velocity, true, BlockMode::Falls);
        close(second.velocity, [0.0, -0.077616, 0.0]);
        assert!(!second.lands);
    }

    #[test]
    fn held_or_young_it_only_slows_down() {
        for mode in [BlockMode::Falls, BlockMode::Snaps, BlockMode::Floats] {
            let step = step([1.0, 0.5, -1.0], [1.0, 0.5, -1.0], false, mode);
            close(step.velocity, [0.98, 0.49, -0.98]);
            assert!(!step.lands);
        }
        assert!(!step([0.0, -1.0, 0.0], [0.0; 3], false, BlockMode::Falls).lands);
    }

    #[test]
    fn the_ground_a_wall_and_the_air_by_mode() {
        let lands = |asked, moved| {
            [BlockMode::Falls, BlockMode::Snaps, BlockMode::Floats]
                .map(|mode| step(asked, moved, true, mode).lands)
        };
        // On the ground, against a wall, against a ceiling, in the air.
        assert_eq!(lands([0.0, -0.5, 0.0], [0.0, -0.2, 0.0]), [true; 3]);
        assert_eq!(lands([0.5, 0.0, 0.0], [0.1, 0.0, 0.0]), [false, true, true]);
        assert_eq!(lands([0.0, 0.5, 0.0], [0.0, 0.1, 0.0]), [false, true, true]);
        assert_eq!(lands([0.5; 3], [0.5; 3]), [false, false, true]);
    }

    #[test]
    fn any_side_stops_it_held_or_not() {
        for free in [true, false] {
            let stopped = |asked, moved| step(asked, moved, free, BlockMode::Falls).stopped;
            assert!(stopped([0.5, 0.0, 0.0], [0.1, 0.0, 0.0]));
            assert!(stopped([0.0, 0.5, 0.0], [0.0, 0.1, 0.0]));
            assert!(stopped([0.0, -0.5, 0.0], [0.0, -0.2, 0.0]));
            assert!(!stopped([0.5; 3], [0.5; 3]));
        }
    }

    #[test]
    fn landing_slows_it_and_a_collision_stops_its_axis() {
        let ground = step([1.0, -0.5, -1.0], [1.0, 0.0, -1.0], true, BlockMode::Falls);
        close(ground.velocity, [0.686, -0.0392, -0.686]);
        let wall = step([1.0, 0.0, 1.0], [0.3, 0.0, 1.0], true, BlockMode::Falls);
        close(wall.velocity, [0.0, -0.0392, 0.98]);
    }

    #[test]
    fn lands_only_where_it_may_stand_in_place_of_something_else() {
        let at = |there, replaceable, survives| landing(CHEST, there, replaceable, survives);
        assert_eq!(at(Some("minecraft:air"), true, true), Landing::Place);
        assert_eq!(at(Some("minecraft:air"), true, false), Landing::Drop);
        assert_eq!(at(Some("minecraft:torch"), false, true), Landing::Drop);
        assert_eq!(at(Some(CHEST), true, true), Landing::Drop);
        assert_eq!(at(None, false, false), Landing::Drop);
        let piston = Some("minecraft:moving_piston");
        assert_eq!(at(piston, false, true), Landing::Wait);
    }

    #[test]
    fn beside_a_portal_the_nearest_ground_comes_before_air_and_air_before_an_item() {
        let cells = || around([0, 101, 8]);
        assert_eq!(cells().len(), 9 * 9 * 6 - 1);
        assert!(!cells().contains(&[0, 101, 8]));
        assert!(cells()[..6].contains(&[0, 101, 7]));

        // A wall of portal from 101 to 103 on ground at 100: in front of it, not in it.
        let wall = |[_, y, z]: [i32; 3]| match (y, z) {
            (..=100, _) | (_, 8) => None,
            (101, _) => Some(Room::Ground),
            _ => Some(Room::Air),
        };
        let (at, room) = best_room(cells(), wall).unwrap();
        assert_eq!((at[0], at[1], (at[2] - 8).abs()), (0, 101, 1));
        assert_eq!(room, Room::Ground);

        let far = |at: [i32; 3]| match at {
            [0, 101, 9] => Some(Room::Item),
            [0, 102, 9] => Some(Room::Air),
            [4, 101, 12] => Some(Room::Ground),
            _ => None,
        };
        assert_eq!(best_room(cells(), far), Some(([4, 101, 12], Room::Ground)));
        let no_ground = |at| far(at).filter(|room| *room != Room::Ground);
        assert_eq!(
            best_room(cells(), no_ground),
            Some(([0, 102, 9], Room::Air))
        );
        assert_eq!(best_room(cells(), |_| None), None);
    }

    #[test]
    fn what_it_carries_is_found_again_under_another_uuid_and_in_no_other_entity() {
        let cargo = Cargo {
            state: state(CHEST, &[]),
            flying: Flying {
                age: 7,
                block_entity: Some(compound([("Items", Tag::List(Vec::new()))])),
                ..Flying::default()
            },
        };
        let mut carrying = Carrying::default();
        carrying.keep(1, 40, cargo.clone());
        carrying.keep(2, 41, Cargo::default());
        for uuid in [Some(1), Some(99), None] {
            let kept = carrying.of(uuid, 40).unwrap();
            assert_eq!(kept.state, cargo.state);
            assert_eq!(kept.flying, cargo.flying);
        }
        assert!(carrying.of(Some(99), 42).is_none());
        let age = carrying.change(None, 40, |flying| {
            flying.age += 1;
            flying.age
        });
        assert_eq!(age, Some(8));
        carrying.forget(Some(1), 40);
        assert!(carrying.of(Some(1), 40).is_none());
        assert!(carrying.of(Some(2), 41).is_some());
    }

    #[test]
    fn the_wait_for_an_unknown_block_starts_again_once_it_was_known() {
        let mut carrying = Carrying::default();
        assert_eq!([carrying.miss(40), carrying.miss(40)], [1, 2]);
        assert_eq!(carrying.miss(41), 1);
        // A block of a mod that is gone is read each tick, and still not known.
        carrying.keep(1, 40, Cargo::default());
        assert_eq!(carrying.miss(40), 3);
        carrying.known(40);
        assert_eq!(carrying.miss(40), 1);
        // Brought to its holder as another entity, it waits on.
        carrying.miss(40);
        let missed = carrying.missed(40);
        carrying.forget(Some(1), 40);
        carrying.go_on_missing(50, missed);
        assert_eq!(carrying.miss(50), 3);
        carrying.go_on_missing(51, carrying.missed(52));
        assert_eq!(carrying.miss(51), 1);
    }

    #[test]
    fn every_portal_is_known() {
        for portal in ["nether_portal", "end_portal", "end_gateway"] {
            assert!(is_portal(&format!("minecraft:{portal}")));
        }
        assert!(!is_portal("minecraft:end_portal_frame"));
        assert!(!is_portal("minecraft:obsidian"));
    }

    #[test]
    fn on_a_slab_its_cell_is_the_slabs() {
        assert_eq!(middle([0.5, 64.5, 0.5])[1].floor(), 64.0);
        assert_eq!(middle([0.5, 65.0, 0.5])[1].floor(), 65.0);
    }

    #[test]
    fn half_a_double_chest_is_taken_whole_and_dry() {
        let half = state(
            CHEST,
            &[
                ("facing", "east"),
                ("type", "left"),
                ("waterlogged", "true"),
            ],
        );
        assert_eq!(left_behind(&half), "minecraft:water");
        let whole = state(
            CHEST,
            &[
                ("facing", "east"),
                ("type", "single"),
                ("waterlogged", "false"),
            ],
        );
        assert_eq!(as_taken(half), whole);
        assert_eq!(left_behind(&whole), "minecraft:air");
    }

    #[test]
    fn other_states_are_taken_as_they_are() {
        for state in [
            state("minecraft:oak_log", &[("axis", "x")]),
            state(
                "minecraft:oak_slab",
                &[("type", "top"), ("waterlogged", "false")],
            ),
            state("minecraft:stone", &[]),
        ] {
            assert_eq!(as_taken(state.clone()), state);
        }
    }

    #[test]
    fn lots_hold_10_to_30_and_lose_nothing() {
        assert_eq!(lots(64, || 0), [10, 10, 10, 10, 10, 10, 4]);
        assert_eq!(lots(64, || 20), [30, 30, 4]);
        assert_eq!(lots(1, || 20), [1]);
        assert!(lots(0, || 20).is_empty());
    }

    #[test]
    fn a_chest_rolls_its_loot_only_while_it_has_no_items() {
        let table = || Tag::String("minecraft:chests/simple_dungeon".into());
        let full = compound([("LootTable", table())]);
        assert_eq!(
            unrolled(&full).as_deref(),
            Some("minecraft:chests/simple_dungeon")
        );
        let opened = compound([("LootTable", table()), ("Items", Tag::List(vec![]))]);
        assert_eq!(unrolled(&opened), None);
        assert_eq!(unrolled(&Compound::new()), None);
    }

    #[test]
    fn reads_the_items_saved() {
        let item = compound([
            ("id", Tag::String("minecraft:diamond".into())),
            ("count", Tag::Int(5)),
        ]);
        let data = compound([("Items", Tag::List(vec![Tag::Compound(item.clone())]))]);
        assert_eq!(saved_items(&data).collect::<Vec<_>>(), [&item]);
        assert_eq!(saved_count(&item), 5);
        assert_eq!(saved_count(&Compound::new()), 1);
        assert_eq!(saved_items(&Compound::new()).count(), 0);
    }

    #[test]
    fn saves_its_contents_but_not_its_flight() {
        let codec = FLYING.codec.as_ref().unwrap();
        let data = compound([("LootTableSeed", Tag::Long(7))]);
        for block_entity in [Some(data), None] {
            let flying = Flying {
                age: 40,
                stopped: true,
                block_entity: block_entity.clone(),
                copy: true,
            };
            let saved = (codec.encode)(&flying).unwrap();
            let loaded = (codec.decode)(&saved).unwrap();
            assert_eq!(
                loaded,
                Flying {
                    block_entity,
                    copy: true,
                    ..Flying::default()
                }
            );
        }
    }
}
