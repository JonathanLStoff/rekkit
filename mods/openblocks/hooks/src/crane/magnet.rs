//! The magnet of each player who wears the crane (`EntityMagnet.PlayerBound`, `CraneRegistry`), and
//! what hangs on it.
//!
//! The game lets nothing ride an entity it does not save, and moves none that is ridden: so what
//! hangs on a magnet is put there at the end of each tick. Whatever ends the hanging only lets go:
//! a block goes back into the world by itself (`carried`), anything else is where it is.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::crane::carried::cell;
use ox::crane::control::{Clicks, reach, under};
use ox::crane::magnet::*;
use ox::crane::smooth::{Line, SERVER, Step, near};
use ox::crane::whitelist::lifts_entity;

use super::{backpack, carried, draw_carried};
use crate::luggage::drop::is_picture;

const PATH: &str = "player_magnet";
pub const KIND: &str = "openblocks:player_magnet";

// ---- what a client knows ---------------------------------------------------

const OWNER: &str = "owner";
const LOAD: &str = "load";
const OVER: &str = "over";
const EXTENDING: &str = "extending";
const HEIGHT: &str = "height";
const AT: [&str; 3] = ["x", "y", "z"];
const NOTHING: i32 = -1;

/// On every magnet, for whoever sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    /// The number of its owner's entity.
    pub owner: i32,
    /// The number of the entity that hangs on it; for a block, of the one that shows it.
    pub load: Option<i32>,
    /// Something is under it that it would take.
    pub over_something: bool,
    /// Which way the line went last.
    pub extending: bool,
    /// Its feet at the end of this tick, and its height with what hangs on it.
    pub at: [f64; 3],
    pub height: f64,
}

pub static SEEN: AttachmentType<Seen> = AttachmentType {
    namespace: "openblocks",
    name: "player_magnet",
    default: Seen::default,
    codec: Some(AttachmentCodec {
        encode: |seen| {
            let mut told = Compound::new();
            told.insert(OWNER.into(), Tag::Int(seen.owner));
            told.insert(LOAD.into(), Tag::Int(seen.load.unwrap_or(NOTHING)));
            told.insert(OVER.into(), Tag::Byte(seen.over_something.into()));
            told.insert(EXTENDING.into(), Tag::Byte(seen.extending.into()));
            let places = AT.into_iter().zip(seen.at).chain([(HEIGHT, seen.height)]);
            for (name, value) in places {
                told.insert(name.into(), Tag::Double(value.to_bits()));
            }
            Ok(told)
        },
        decode: |told| {
            let number = |key: &str| match told.get(&key.into()) {
                Some(Tag::Int(value)) => *value,
                _ => NOTHING,
            };
            let is = |key: &str| matches!(told.get(&key.into()), Some(Tag::Byte(1)));
            let place = |key: &str| match told.get(&key.into()) {
                Some(Tag::Double(value)) => f64::from_bits(*value),
                _ => 0.0,
            };
            Ok(Seen {
                owner: number(OWNER),
                load: Some(number(LOAD)).filter(|&load| load != NOTHING),
                over_something: is(OVER),
                extending: is(EXTENDING),
                at: AT.map(place),
                height: place(HEIGHT),
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

// ---- the cranes ------------------------------------------------------------

/// What the server knows of a player's crane. Never saved, as in the original.
#[derive(Debug, Default)]
struct Crane {
    line: Line,
    clicks: Clicks,
    magnet: Option<EntityRef>,
    load: Option<EntityRef>,
    over_something: bool,
}

static CRANES: Mutex<BTreeMap<u128, Crane>> = Mutex::new(BTreeMap::new());

/// Never held while the game is asked anything.
fn cranes() -> MutexGuard<'static, BTreeMap<u128, Crane>> {
    CRANES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Asks the player's crane, or changes it.
fn crane<R>(player: u128, ask: impl FnOnce(&mut Crane) -> R) -> Option<R> {
    cranes().get_mut(&player).map(ask)
}

fn load_of(player: u128) -> Option<EntityRef> {
    crane(player, |crane| crane.load).flatten()
}

pub fn server_stopped() {
    cranes().clear();
}

struct Magnet;

#[mod_api::horizon_part]
impl EntityPart for Magnet {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        let magnet = event.entity;
        let owner = cranes()
            .iter()
            .find_map(|(&owner, crane)| (crane.magnet == Some(magnet)).then_some(owner));
        // One from a command, or one whose player is somewhere else by now.
        let follows = owner.is_some_and(|owner| follow(host, owner, magnet).is_some());
        if !follows && host.entity_is_valid(magnet) {
            magnet.discard(host);
        }
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    if let Err(error) = r.declare_general_entity(
        PATH,
        GeneralEntityCategory::Misc,
        SIZE,
        SIZE,
        GeneralSavePolicy::NoSave,
        true,
        carried::TRACKING_CHUNKS,
        1,
        1,
        &[],
    ) {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    r.entity_part(KIND, Magnet);
}

fn owner(host: &dyn ServerHost, player: PlayerRef) -> Owner {
    let body = player.entity();
    Owner {
        alive: body.is_alive(host) == Some(true),
        wears_crane: backpack::is_worn(host, body),
    }
}

fn is_in(host: &dyn ServerHost, entity: EntityRef, level: LevelRef) -> bool {
    host.entity_is_valid(entity)
        && entity
            .level(host)
            .is_some_and(|is| is.dimension() == level.dimension())
}

/// The end of the player's own tick: who wears the crane has a magnet beside him, nobody else.
pub fn player_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let owner = owner(&*host, player);
    if !owner.has_magnet() {
        end(host, uuid);
        if !owner.alive {
            // He comes back as another one, with a new line.
            cranes().remove(&uuid);
        }
        return;
    }
    let Some(level) = player.level(&*host) else {
        return;
    };
    let magnet = cranes().entry(uuid).or_default().magnet;
    if !magnet.is_some_and(|magnet| is_in(&*host, magnet, level)) {
        end(host, uuid);
        appear(host, uuid, player, level);
    }
}

/// A new magnet where the player's belongs, as soon as there is a place.
fn appear(
    host: &mut dyn ServerHost,
    uuid: u128,
    player: PlayerRef,
    level: LevelRef,
) -> Option<EntityRef> {
    let body = player.entity();
    let feet = body.position(&*host)?;
    let [yaw, _] = body.rotation(&*host)?;
    let length = crane(uuid, |crane| crane.line.length)?;
    let at = top(feet, yaw, length);
    let chunk = [at[0], at[2]].map(|c| c.floor() as i32 >> 4);
    let there = level.chunk_ref(&*host, chunk);
    if !there.is_some_and(|chunk| chunk.loaded(&*host)) {
        return None;
    }
    let spawn = EntitySpawn::new(SpawnBody::General);
    let magnet = level.spawn_entity(host, KIND, at, &spawn)?;
    let seen = Seen {
        owner: body.id() as i32,
        at,
        height: SIZE,
        ..Seen::default()
    };
    if let Err(error) = SEEN.set(host.attachments(), Holder::Entity(magnet.id()), seen) {
        log::error!("{KIND}: nobody is told of it: {error:?}");
    }
    crane(uuid, |crane| crane.magnet = Some(magnet));
    Some(magnet)
}

/// The magnet goes, and lets go of what hangs on it.
fn end(host: &mut dyn ServerHost, player: u128) -> Option<EntityRef> {
    let load = release(player);
    let magnet = crane(player, |crane| {
        crane.over_something = false;
        crane.magnet.take()
    });
    if let Some(magnet) = magnet.flatten()
        && host.entity_is_valid(magnet)
    {
        magnet.discard(host);
    }
    load
}

/// What hung on the player's magnet hangs there no more.
fn release(player: u128) -> Option<EntityRef> {
    let load = crane(player, |crane| crane.load.take()).flatten()?;
    carried::let_go(load);
    Some(load)
}

/// He goes, and all he holds is saved without him: a block is put down at once.
pub fn player_leaving(host: &mut dyn ServerHost, player: u128) {
    if let Some(load) = end(host, player)
        && carried::is_one(&*host, load)
    {
        carried::put_down(host, load);
    }
    cranes().remove(&player);
}

// ---- a tick ----------------------------------------------------------------

/// The magnet's own tick (`EntityMagnet.onUpdate`); None when it is to go.
fn follow(host: &mut dyn ServerHost, uuid: u128, magnet: EntityRef) -> Option<()> {
    let player = host.player(uuid)?;
    let level = player.level(&*host)?;
    if !is_in(&*host, magnet, level) || !owner(&*host, player).has_magnet() {
        end(host, uuid);
        return None;
    }
    let load = load_of(uuid).and_then(|load| load.dimensions(&*host));
    let [width, height] = size(load);
    let has = magnet.dimensions(&*host)?;
    if (has[0] - width).abs() > 0.001 || (has[1] - height).abs() > 0.001 {
        magnet.set_dimensions(host, width, height);
    }
    let body = player.entity();
    let length = crane(uuid, |crane| crane.line.length)?;
    let [yaw, _] = body.rotation(&*host)?;
    let target = target(body.position(&*host)?, yaw, length, height);
    let from = magnet.position(&*host)?;
    let way = match SERVER.step(from, target) {
        Step::Jump if near(from, target) => std::array::from_fn(|i| target[i] - from[i]),
        Step::Jump => {
            // The game teleports no entity of a mod: a new one takes over, with all that hangs on
            // this one. Until there is a place for it, all stays here.
            if appear(host, uuid, player, level).is_some() {
                magnet.discard(host);
            }
            return Some(());
        }
        Step::Move(way) => way,
    };
    if way != [0.0; 3] {
        magnet.displace(host, way, MoveCause::SelfMovement);
    }
    let over = targets(&*host, level, magnet, body).next().is_some();
    crane(uuid, |crane| crane.over_something = over);
    Some(())
}

/// What the magnet can take of all that is alive or moves (`detectEntityTargets`).
fn targets(
    host: &dyn ServerHost,
    level: LevelRef,
    magnet: EntityRef,
    owner: EntityRef,
) -> impl Iterator<Item = EntityRef> {
    let around = magnet.bounding_box(host).and_then(|own| {
        let [low, high] = reach(own);
        level.entities_in(host, low, high)
    });
    around.unwrap_or_default().into_iter().filter(move |&one| {
        let Some(kind) = entity_name(host, one) else {
            return false;
        };
        one != owner
            && lifts_entity(&kind, host.living(one).is_some())
            && one.is_alive(host) != Some(false)
            && one.spectator(host) != Some(true)
            && !host
                .item_entity(one)
                .is_some_and(|item| is_picture(host, item))
    })
}

fn entity_name(host: &dyn ServerHost, entity: EntityRef) -> Option<String> {
    Some(entity.kind(host)?.id(host).to_string())
}

/// The end of a level's tick: all that hangs is where its magnet is now.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let all: Vec<_> = cranes()
        .iter()
        .filter_map(|(&player, crane)| Some((player, crane.magnet?)))
        .collect();
    for (uuid, magnet) in all {
        let Some(player) = host.player(uuid) else {
            // He is gone without a word.
            end(host, uuid);
            cranes().remove(&uuid);
            continue;
        };
        if !is_in(&*host, magnet, level) {
            continue;
        }
        if let (Some(load), Some(at)) = (load_of(uuid), magnet.position(&*host)) {
            match carry(host, level, load, at) {
                Some(load) => {
                    crane(uuid, |crane| crane.load = Some(load));
                }
                None => {
                    release(uuid);
                }
            }
        }
        tell(host, uuid, player, magnet);
    }
}

/// Puts what hangs on a magnet to `at`; None when it does not hang there any more.
fn carry(
    host: &mut dyn ServerHost,
    level: LevelRef,
    load: EntityRef,
    at: [f64; 3],
) -> Option<EntityRef> {
    /// So far a player is pushed; from further off he is put there.
    const PUSHED: f64 = 8.0;
    if !is_in(&*host, load, level) || load.is_alive(&*host) == Some(false) {
        return None;
    }
    if carried::is_one(&*host, load) {
        return carried::move_to(host, load, at);
    }
    if load.is_passenger(&*host) == Some(true) {
        return None;
    }
    let from = load.position(&*host)?;
    let way: [f64; 3] = std::array::from_fn(|i| at[i] - from[i]);
    let player = host.living(load).and_then(|living| living.player(&*host));
    if let Some(player) = player {
        // As from anything he rides, he gets off by sneaking.
        if load.is_shift_key_down(&*host) == Some(true) || load.spectator(&*host) == Some(true) {
            return None;
        }
        // His own client moves him: it is told how fast.
        if way.iter().any(|c| c.abs() > PUSHED) {
            load.teleport_to(host, at, None);
        } else {
            player.set_velocity(host, way);
        }
    } else {
        if way.iter().any(|c| c.abs() > 1e-6) && !load.teleport_to(host, at, None) {
            return None;
        }
        load.set_velocity(host, [0.0; 3]);
    }
    load.reset_fall_distance(host);
    Some(load)
}

fn tell(host: &mut dyn ServerHost, uuid: u128, player: PlayerRef, magnet: EntityRef) -> Option<()> {
    let at = magnet.position(&*host)?;
    let holder = Holder::Entity(magnet.id());
    let old = SEEN.get(host.attachments(), holder).ok()?;
    let picks = settings().magnet.pick_entities;
    let load = load_of(uuid);
    let [_, height] = size(load.and_then(|load| load.dimensions(&*host)));
    let shown = load.map(|load| draw_carried::display(load).unwrap_or(load));
    let new = crane(uuid, |crane| Seen {
        owner: player.entity().id() as i32,
        load: shown.map(|load| load.id() as i32),
        over_something: crane.over_something && picks,
        extending: crane.line.extending,
        at,
        height,
    })?;
    if new != old
        && let Err(error) = SEEN.set(host.attachments(), holder, new)
    {
        log::error!("{KIND}: nobody is told where it is: {error:?}");
    }
    Some(())
}

// ---- the control -----------------------------------------------------------

/// The press of the right button.
pub fn press(player: u128, sneaks: bool) {
    let by_sneaking = settings().crane.boring_mode;
    crane(player, |crane| crane.line.press(by_sneaking, sneaks));
}

/// A tick with the right button held.
pub fn line_moves(host: &dyn ServerHost, player: PlayerRef) {
    if backpack::is_worn(host, player.entity()) {
        crane(player.uuid(), |crane| crane.line.moves());
    }
}

/// The left button: takes something, or lets it go (`toggleMagnet`).
pub fn click(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let uuid = player.uuid();
    let level = player.level(&*host)?;
    let now = level.game_time(&*host)?;
    if !crane(uuid, |crane| crane.clicks.counts(now))? {
        return None;
    }
    let magnet = crane(uuid, |crane| crane.magnet)??;
    if !is_in(&*host, magnet, level) || !owner(&*host, player).has_magnet() {
        return None;
    }
    if let Some(load) = load_of(uuid) {
        // A block stays on the magnet where there is no room for it.
        if carried::is_one(&*host, load) {
            let at = load.position(&*host)?;
            if !carried::is_air(&*host, level, cell(at)) {
                return None;
            }
        }
        release(uuid);
        return Some(());
    }
    let settings = settings();
    let picks = &settings.magnet;
    let target = if picks.pick_entities {
        targets(&*host, level, magnet, player.entity()).next()
    } else {
        None
    };
    if let Some(target) = target {
        return hang(host, uuid, target);
    }
    if picks.pick_blocks {
        let at = magnet.position(&*host)?;
        let block = carried::take(host, level, under(at), at, Some(player))?;
        carried::hold(block);
        crane(uuid, |crane| crane.load = Some(block));
        return Some(());
    }
    None
}

/// Hangs `target` on the player's magnet. It comes off whatever it rode or hung on.
fn hang(host: &mut dyn ServerHost, player: u128, target: EntityRef) -> Option<()> {
    if target.is_passenger(&*host) == Some(true) && !target.stop_riding(host) {
        return None;
    }
    let mut cranes = cranes();
    for crane in cranes.values_mut() {
        crane.load.take_if(|load| *load == target);
    }
    cranes.get_mut(&player)?.load = Some(target);
    Some(())
}

/// What hangs on a magnet boards nothing.
pub fn entity_mount(event: &EntityMountEvent<'_>) -> Flow {
    let hangs = |crane: &Crane| crane.load.is_some_and(|load| load.id() == event.entity);
    if event.mounting && cranes().values().any(hangs) {
        return Flow::Cancel;
    }
    Flow::Continue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_reads_what_the_server_tells() {
        let codec = SEEN.codec.as_ref().unwrap();
        let seen = Seen {
            owner: 12,
            load: Some(34),
            over_something: true,
            extending: true,
            at: [1.5, 64.05, -3.25],
            height: 1.4,
        };
        for seen in [seen, Seen { load: None, ..seen }] {
            let told = (codec.encode)(&seen).unwrap();
            assert_eq!((codec.decode)(&told).unwrap(), seen);
        }
    }
}
