//! The hang glider in the world: on the server the entity that follows its player, on the player's
//! own client the flight. A client moves its player itself, so the server only keeps the player
//! from counting the fall: a motion sent from there every tick would come late and jerk.

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::*;
use ox::base::config::settings;
use ox::glider::entity::{EYES, Gliders, Out, Owner, Turn, over, same_way};
use ox::glider::flight::Flight;
use ox::glider::item::ITEM;
use ox::glider::thermal::{Air, Thermals, day_of_year};

use super::audio;

const PATH: &str = "hang_glider";
const KIND: &str = "openblocks:hang_glider";
/// The size of an entity of the original that sets none.
const WIDTH: f64 = 0.6;
const HEIGHT: f64 = 1.8;
/// Its size while it is pushed after its player.
const POINT: f64 = 0.01;
/// The original's 64 blocks.
const TRACKING_CHUNKS: i32 = 4;

const DAY: &str = "day";
const DEPLOYED: &str = "deployed";

/// On each player with a glider, for everyone who sees them. The entity itself tells a client
/// nothing: the game draws no entity type a mod declares.
pub static OUT: AttachmentType<Out> = AttachmentType {
    namespace: "openblocks",
    name: "hang_glider",
    default: Out::default,
    codec: Some(AttachmentCodec {
        encode: |out| {
            let mut told = Compound::new();
            told.insert(DAY.into(), Tag::Int(out.day));
            told.insert(DEPLOYED.into(), Tag::Byte(out.deployed.into()));
            Ok(told)
        },
        decode: |told| {
            let day = match told.get(&DAY.into()) {
                Some(Tag::Int(day)) => *day,
                _ => 1,
            };
            let deployed = matches!(told.get(&DEPLOYED.into()), Some(Tag::Byte(1)));
            Ok(Out { day, deployed })
        },
    }),
    copy_on_death: false,
    sync: true,
};

/// The server's gliders.
static GLIDERS: LazyLock<Mutex<Gliders<EntityRef>>> = LazyLock::new(Mutex::default);

/// The flight of this client's own player.
struct Own {
    flight: Flight,
    thermals: Thermals,
}

static OWN: Mutex<Option<Own>> = Mutex::new(None);

/// Which way each player with a glider is turned.
static TURNS: Mutex<BTreeMap<u128, Turn>> = Mutex::new(BTreeMap::new());

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn gliders() -> MutexGuard<'static, Gliders<EntityRef>> {
    lock(&GLIDERS)
}

struct Glider;

#[mod_api::horizon_part]
impl EntityPart for Glider {
    /// It follows in its player's tick. One without a player, from a command, is none.
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        if !gliders().has(event.entity) {
            event.entity.discard(host);
        }
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    if let Err(error) = r.declare_general_entity(
        PATH,
        GeneralEntityCategory::Misc,
        WIDTH,
        HEIGHT,
        GeneralSavePolicy::NoSave,
        true,
        TRACKING_CHUNKS,
        1,
        1,
        &[],
    ) {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    r.entity_part(KIND, Glider);
}

/// Whether the player's glider is there.
pub fn is_out(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let glider = gliders().of(player.uuid());
    glider.is_some_and(|glider| host.entity_is_valid(glider))
}

/// Takes a glider out for a player who has none.
pub fn take_out(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    spawn(host, player)?;
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let out = Out {
        day: day_of_year(since.map_or(0, |since| since.as_secs())),
        // Until the player's next tick says otherwise, as in the original.
        deployed: true,
    };
    if let Err(error) = OUT.set(host, Holder::Player(player.uuid()), out) {
        log::error!("nobody is told of a hang glider: {error:?}");
    }
    Some(())
}

/// A new glider over its player, in the place of the one before.
fn spawn(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let body = player.entity();
    let level = body.level(&*host)?;
    let feet = body.position(&*host)?;
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = turned(&*host, body);
    let glider = level.spawn_entity(host, KIND, over(feet), &spawn)?;
    let before = gliders().put(player.uuid(), glider);
    if let Some(before) = before {
        before.discard(host);
    }
    Some(())
}

/// The way the player's body and view turn, which the glider has too.
fn turned(host: &dyn ServerHost, body: EntityRef) -> Option<[f32; 2]> {
    let [yaw, pitch] = body.rotation(host)?;
    Some([body.body_yaw(host).unwrap_or(yaw), pitch])
}

/// Puts a player's glider away, whatever became of it.
pub fn put_away(host: &mut dyn ServerHost, player: u128) {
    lock(&TURNS).remove(&player);
    let glider = gliders().take(player);
    if let Some(glider) = glider {
        glider.discard(host);
    }
    if let Err(error) = OUT.remove(host, Holder::Player(player)) {
        log::debug!("the hang glider of a player who left: {error:?}");
    }
}

/// A player saved with a glider out has none any more.
pub fn player_logged_in(host: &mut dyn ServerHost, player: u128) {
    put_away(host, player);
}

pub fn player_logged_out(host: &mut dyn ServerHost, player: u128) {
    put_away(host, player);
}

pub fn server_stopped() {
    *gliders() = Gliders::default();
    lock(&TURNS).clear();
}

pub fn player_tick_pre(host: &mut HostSide, player: PlayerRef) {
    match host {
        HostSide::Server(host) => follow(&mut **host, player),
        HostSide::Client(host) => {
            if host.local_player() == Some(player) {
                fly(&mut **host, player);
            }
        }
    }
}

/// The server's part of a tick: the glider goes where its player is.
fn follow(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    // Its own statement: the lock must be free again before the game is asked anything.
    let glider = gliders().of(uuid);
    let Some(glider) = glider else {
        return;
    };
    let owner = owner(host, player, glider);
    if !owner.is_some_and(|owner| owner.keeps_it()) || carry(host, player, glider).is_none() {
        put_away(host, uuid);
        return;
    }
    let deployed = owner.is_some_and(|owner| owner.flies());
    if deployed {
        player.entity().reset_fall_distance(host);
    }
    let holder = Holder::Player(uuid);
    let told = OUT.get_existing(host, holder);
    if let Ok(Some(told)) = told
        && told.deployed != deployed
        && let Err(error) = OUT.set(host, holder, Out { deployed, ..told })
    {
        log::error!("nobody is told that a hang glider opens: {error:?}");
    }
}

fn owner(host: &dyn ServerHost, player: PlayerRef, glider: EntityRef) -> Option<Owner> {
    let body = player.entity();
    let living = host.living(body)?;
    let here = body.level(host)?;
    let held = living.equipment(host, EquipmentSlot::MainHand);
    Some(Owner {
        alive: body.is_alive(host) == Some(true),
        holds_it: held.is_some_and(|stack| stack.item().id(host) == ITEM),
        beside_it: host.entity_is_valid(glider)
            && glider
                .level(host)
                .is_some_and(|level| level.dimension() == here.dimension()),
        on_ground: body.on_ground(host)?,
        in_water: body.is_in_water(host)?,
        sleeping: living.is_sleeping(host)?,
    })
}

/// The game neither teleports nor turns a mod's entity, it only pushes one. As a point the glider
/// goes through the air its player's body just went through, where its whole box would hang on every
/// ceiling. A new glider takes its place when the push does not reach, as after a teleport, and
/// when the player rests in a new direction.
fn carry(host: &mut dyn ServerHost, player: PlayerRef, glider: EntityRef) -> Option<()> {
    let body = player.entity();
    let goal = over(body.position(&*host)?);
    let from = glider.position(&*host)?;
    if !close(from, goal) {
        let way = std::array::from_fn(|i| goal[i] - from[i]);
        glider.set_dimensions(host, POINT, POINT);
        glider.displace(host, way, MoveCause::SelfMovement);
        glider.set_dimensions(host, WIDTH, HEIGHT);
    }
    let there = glider.position(&*host).is_some_and(|at| close(at, goal));
    let way = turned(&*host, body)?;
    let rests = lock(&TURNS).entry(player.uuid()).or_default().rests(way);
    let behind = || {
        let has = glider.rotation(&*host);
        has.is_some_and(|has| !same_way(has, way))
    };
    if !there || (rests && behind()) {
        spawn(host, player)?;
    }
    Some(())
}

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.001)
}

/// The client's part: its own player's motion, and what the variometer hears of it.
fn fly(host: &mut dyn ClientHost, player: PlayerRef) {
    let out = OUT.get_existing(host, Holder::Player(player.uuid()));
    let held = host.local_equipment(EquipmentSlot::MainHand);
    let holds_it = held.is_some_and(|stack| stack.item().id(&*host) == ITEM);
    let Some(out) = out.ok().flatten().filter(|_| holds_it) else {
        if lock(&OWN).take().is_some() {
            audio::ends();
        }
        return;
    };
    let body = player.entity();
    let sleeping = host
        .living(body)
        .and_then(|living| living.is_sleeping(&*host));
    let flies = !host.local_is_on_ground()
        && body.is_in_water(&*host) != Some(true)
        && sleeping != Some(true);
    let motion = flies.then(|| body.velocity(&*host)).flatten();
    let sneaking = body.is_shift_key_down(&*host) == Some(true);
    let yaw = host.local_rotation().map_or(0.0, |[yaw, _]| yaw);
    let air = air(&*host, body);

    let mut own = lock(&OWN);
    let own = own.get_or_insert_with(|| Own {
        flight: Flight::default(),
        thermals: Thermals::new(out.day),
    });
    if own.thermals.day() != out.day {
        own.thermals = Thermals::new(out.day);
    }
    let noise = || air.map_or(0.0, |air| own.thermals.noise(&air));
    let new = motion.and_then(|motion| own.flight.tick(motion, yaw, sneaking, noise));
    if let Some(new) = new {
        host.set_local_player_velocity(new);
        host.reset_local_fall_distance();
    }
    audio::glides(flies, new.map(|[_, vertical, _]| vertical));
}

/// None while the setting is off: then the air stands still.
fn air(host: &dyn ClientHost, body: EntityRef) -> Option<Air> {
    if !settings().hangglider.enable_thermal {
        return None;
    }
    let level = body.level(host)?;
    let [x, y, z] = body.position(host)?;
    let column = [x, y, z].map(|c| c.floor() as i32);
    Some(Air {
        at: [x, y + EYES, z],
        time: level.day_time(host)?,
        overworld: level.dimension_id().to_string() == "minecraft:overworld",
        raining: level.is_raining(host) == Some(true),
        wet_biome: level.precipitation_at(host, column).is_some(),
    })
}

pub fn left_the_world() {
    *lock(&OWN) = None;
    audio::ends();
}
