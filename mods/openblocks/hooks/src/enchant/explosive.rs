//! Explosive armour. The game tells of a landing and of a hit in the middle of them, where nothing
//! can explode: the blast follows at the start of the player's next tick, or right before the
//! player dies.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::enchant::explosive::{
    Boost, GUNPOWDER, ID, Level, Piece, answers, falls, level as level_of, order,
};

const PLAYER: &str = "minecraft:player";
/// The inventory without armour and off hand.
const MAIN: u32 = 36;
/// How long a boost is told to a client, in ticks.
const TOLD: i64 = 40;

const VALUE: &str = "value";
const TIME: &str = "time";

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// The boost of a player who landed at `time`, for their own game: a client moves its player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Told {
    value: f64,
    time: i64,
}

static TOLD_BOOST: AttachmentType<Told> = AttachmentType {
    namespace: "openblocks",
    name: "explosive_boost",
    default: Told::default,
    codec: Some(AttachmentCodec {
        encode: |told| {
            let mut out = Compound::new();
            out.insert(VALUE.into(), Tag::Double(told.value.to_bits()));
            out.insert(TIME.into(), Tag::Long(told.time));
            Ok(out)
        },
        decode: |read| {
            Ok(Told {
                value: match read.get(&VALUE.into()) {
                    Some(&Tag::Double(bits)) => f64::from_bits(bits),
                    _ => 0.0,
                },
                time: match read.get(&TIME.into()) {
                    Some(&Tag::Long(time)) => time,
                    _ => 0,
                },
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

#[derive(Clone, Copy, Debug)]
enum Cause {
    /// After a fall of so many blocks.
    Landing(f64),
    Hit([Piece; 3]),
}

struct Server {
    /// Whose boots can pay for a blast, and whether they sneak.
    boots: BTreeMap<u32, bool>,
    waiting: Vec<(u32, Cause)>,
    /// Gunpowder burnt while dying: the game changes no inventory then.
    debts: BTreeMap<u128, u32>,
}

static SERVER: Mutex<Server> = Mutex::new(Server {
    boots: BTreeMap::new(),
    waiting: Vec::new(),
    debts: BTreeMap::new(),
});

/// This client's own player.
#[derive(Default)]
struct Own {
    player: u32,
    seen: Told,
    boost: Option<Boost>,
    /// Sideways, for the tick after a boosted jump.
    push: Option<[f64; 2]>,
}

static OWN: Mutex<Option<Own>> = Mutex::new(None);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn living_fall(context: &dyn LoopContext, event: &LivingFallEvent<'_>) -> Flow {
    if context.side() != LoopSide::Server || event.kind != PLAYER {
        return Flow::Continue;
    }
    let mut server = lock(&SERVER);
    match server.boots.get(&event.entity) {
        Some(&sneaking) if falls(event.distance, sneaking) => {}
        _ => return Flow::Continue,
    }
    let landing = Cause::Landing(event.distance);
    server.waiting.push((event.entity, landing));
    Flow::Cancel
}

/// The hit itself goes on.
pub fn living_incoming_damage(
    level: &mut dyn LevelRandomHost,
    event: &LivingIncomingDamageEvent<'_>,
) {
    let from_somebody = event.source.causing != 0 || event.source.direct != 0;
    if event.kind != PLAYER || !answers(event.source.damage_type, from_somebody) {
        return;
    }
    let order = level
        .with_random(|random| order(|n| random.next_int_bound(n as i32).map_or(0, |it| it as u32)));
    if let Some(order) = order {
        lock(&SERVER)
            .waiting
            .push((event.entity as u32, Cause::Hit(order)));
    }
}

pub fn player_tick_pre(host: &mut HostSide, player: PlayerRef) {
    match host {
        HostSide::Server(host) => {
            // The game settles a death only after a few more ticks of the dead.
            let dying = player.entity().is_alive(&**host) == Some(false);
            if !dying {
                settle(&mut **host, player);
            }
            blast(&mut **host, player, dying);
            forget_boost(&mut **host, player);
            look_at_boots(&**host, player);
        }
        HostSide::Client(host) => {
            if host.local_player() == Some(player) {
                own_tick(&mut **host, player);
            }
        }
    }
}

/// What waits for a player, before they die of it and drop their gunpowder.
pub fn living_death(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) -> Option<()> {
    if event.kind != PLAYER {
        return None;
    }
    let player = host.living(event.entity_ref(host)?)?.player(host)?;
    blast(host, player, true);
    Some(())
}

pub fn left(player: u32) {
    let mut server = lock(&SERVER);
    server.boots.remove(&player);
    server.waiting.retain(|(of, _)| *of != player);
}

pub fn server_stopped() {
    let mut server = lock(&SERVER);
    server.boots.clear();
    server.waiting.clear();
    server.debts.clear();
}

/// What a dying player burnt does not lie on the ground, nor in a grave.
pub fn living_drops(host: &dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Option<()> {
    let debt = lock(&SERVER).debts.get(&event.player?).copied()?;
    let at = event
        .drops
        .iter()
        .position(|drop| drop.stack.count() >= debt && drop.stack.item().id(host) == GUNPOWDER)?;
    lock(&SERVER).debts.remove(&event.player?);
    let stack = &mut event.drops[at].stack;
    let left = stack.count() - debt;
    if left == 0 || stack.set_count(left).is_err() {
        event.drops.remove(at);
    }
    Some(())
}

/// The same for one who kept their inventory.
fn settle(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let debt = lock(&SERVER).debts.remove(&player.uuid())?;
    let slots = player.inventory_slots(&*host)?;
    let (at, mut stack) = slots.into_iter().find(|(at, stack)| {
        *at < MAIN && stack.count() >= debt && stack.item().id(&*host) == GUNPOWDER
    })?;
    let left = stack.count() - debt;
    let left = (left > 0).then(|| stack.set_count(left).map(|()| stack));
    if let Err(error) = player.set_inventory_slot(host, at, left.transpose().ok()?) {
        log::error!("gunpowder burnt at a death is still there: {error:?}");
    }
    Some(())
}

fn blast(host: &mut dyn ServerHost, player: PlayerRef, dying: bool) {
    let body = player.entity();
    let id = body.id();
    let mut causes = Vec::new();
    lock(&SERVER).waiting.retain(|&(of, cause)| {
        if of == id {
            causes.push(cause);
        }
        of != id
    });
    for cause in causes {
        let (level, radius) = match cause {
            Cause::Landing(height) => {
                let Some(level) = pay(host, player, EquipmentSlot::Feet, dying) else {
                    continue;
                };
                tell(host, player, level.boost(height));
                (level, level.jump_blast)
            }
            Cause::Hit(order) => {
                let paid = order.into_iter().find_map(|piece| {
                    let slot = match piece {
                        Piece::Helmet => EquipmentSlot::Head,
                        Piece::Chestplate => EquipmentSlot::Chest,
                        Piece::Leggings => EquipmentSlot::Legs,
                    };
                    pay(host, player, slot, dying)
                });
                let Some(level) = paid else {
                    continue;
                };
                (level, level.armour_blast)
            }
        };
        explode(host, body, radius, level.breaks_blocks);
    }
}

/// The level of a piece that has its gunpowder: it is used up now.
fn pay(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    slot: EquipmentSlot,
    dying: bool,
) -> Option<&'static Level> {
    let living = host.living(player.entity())?;
    let level = level_of(living.enchantment_level(&*host, slot, ID)?)?;
    let (at, mut stack) = gunpowder(&*host, player, level)?;
    if player.is_creative(&*host) == Some(true) {
        return Some(level);
    }
    if dying {
        let mut server = lock(&SERVER);
        *server.debts.entry(player.uuid()).or_default() += level.gunpowder;
        return Some(level);
    }
    let left = stack.count().checked_sub(level.gunpowder)?;
    let left = (left > 0).then(|| stack.set_count(left).map(|()| stack));
    let left = left.transpose().ok()?;
    if let Err(error) = player.set_inventory_slot(host, at, left) {
        log::error!("no blast without its gunpowder: {error:?}");
        return None;
    }
    let _ = living.hurt_and_break(host, slot, 1);
    Some(level)
}

fn gunpowder(host: &dyn Host, player: PlayerRef, level: &Level) -> Option<(u32, ItemStack)> {
    let mut slots = player.inventory_slots(host)?;
    slots.retain(|(at, stack)| *at < MAIN && stack.item().id(host) == GUNPOWDER);
    let counts = slots.iter().map(|(at, stack)| (*at, stack.count()));
    let (paid, _) = level.pays(counts)?;
    slots.into_iter().find(|(at, _)| *at == paid)
}

/// The player is the source: a blast never hurts or pushes its own.
fn explode(host: &mut dyn ServerHost, body: EntityRef, radius: f32, breaks: bool) -> Option<()> {
    let at = body.position(&*host)?;
    let level = body.level(&*host)?;
    let blocks = if breaks && settings().features.explosive_enchant_grief {
        ExplosionInteraction::Block
    } else {
        ExplosionInteraction::None
    };
    let done = level.explode(
        host,
        Some(body),
        at,
        radius,
        false,
        blocks,
        ExplosionSettings::default(),
    );
    if let Err(error) = done {
        log::error!("explosive armour does not explode: {error:?}");
    }
    Some(())
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, boost: Boost) -> Option<()> {
    let time = player.entity().level(&*host)?.game_time(&*host)?;
    let told = Told {
        value: boost.value(),
        time,
    };
    if let Err(error) = TOLD_BOOST.set(host, Holder::Player(player.uuid()), told) {
        log::error!("no high jump after a blast: {error:?}");
    }
    Some(())
}

fn forget_boost(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let holder = Holder::Player(player.uuid());
    let told = TOLD_BOOST.get_existing(host, holder).ok()??;
    let time = player.entity().level(&*host)?.game_time(&*host)?;
    if !(0..TOLD).contains(&(time - told.time)) {
        let _ = TOLD_BOOST.remove(host, holder);
    }
    Some(())
}

fn look_at_boots(host: &dyn ServerHost, player: PlayerRef) {
    let body = player.entity();
    let level = host
        .living(body)
        .and_then(|it| it.enchantment_level(host, EquipmentSlot::Feet, ID))
        .and_then(level_of);
    let pays = level.is_some_and(|level| gunpowder(host, player, level).is_some());
    let sneaking = pays && body.is_shift_key_down(host) == Some(true);
    let mut server = lock(&SERVER);
    if pays {
        server.boots.insert(body.id(), sneaking);
    } else {
        server.boots.remove(&body.id());
    }
}

fn own_tick(host: &mut dyn ClientHost, player: PlayerRef) -> Option<()> {
    let body = player.entity();
    let told = TOLD_BOOST
        .get_existing(host, Holder::Player(player.uuid()))
        .ok()
        .flatten();
    let now = body.level(&*host)?.game_time(&*host)?;
    let alive = body.is_alive(&*host) != Some(false);

    let push = {
        let mut own = lock(&OWN);
        let own = own.get_or_insert_default();
        if own.player != body.id() {
            *own = Own {
                player: body.id(),
                ..Own::default()
            };
        }
        if let Some(told) = told
            && told != own.seen
        {
            own.seen = told;
            // An older one was told before this player came into the world.
            if now - told.time < TOLD {
                own.boost = Boost::read(told.value);
            }
        }
        if !alive {
            own.boost = None;
        }
        own.push.take()
    };
    let [x, z] = push?;
    let [vx, vy, vz] = body.velocity(&*host)?;
    host.set_local_player_velocity([vx + x, vy, vz + z]);
    Some(())
}

/// Upwards the boost is in the jump itself. The game may ask again for the same jump.
pub fn living_jump_power(context: &dyn LoopContext, event: &mut LivingJumpPowerEvent<'_>) {
    if context.side() != LoopSide::Client || event.kind != PLAYER {
        return;
    }
    if let Some(own) = &*lock(&OWN)
        && own.player == event.entity
        && let Some(boost) = own.boost
    {
        event.power *= boost.upwards() as f32;
    }
}

/// One jump uses the boost up.
pub fn living_jump_velocity(context: &dyn LoopContext, event: &LivingJumpVelocityEvent<'_>) {
    if context.side() != LoopSide::Client || event.kind != PLAYER {
        return;
    }
    if let Some(own) = &mut *lock(&OWN)
        && own.player == event.entity
        && let Some(boost) = own.boost.take()
    {
        own.push = Some(boost.push(event.velocity));
    }
}
