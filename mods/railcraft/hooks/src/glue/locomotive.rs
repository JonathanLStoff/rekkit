//! The steam locomotive on the game's minecart: placing it, driving it each tick, what it keeps, and what
//! the tracks ask of it. The rules are `rail::locomotive`.

use mod_api::*;
use rail::locomotive::{HEAT_MAX, Loco, Mode, STEAM_MB, Speed, WATER_MB, hits, road_kill_damage};
use rekkit_hooks::{Game, Stack, bridge};
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

const ITEM: &str = "railcraft:steam_locomotive";
const SHOWN: &str = "railcraft:cart_locomotive";
const MINECART: &str = "minecraft:minecart";
const WATER_BUCKET: &str = "minecraft:water_bucket";
const OVERALLS: &str = "railcraft:overalls";
const BUCKET: &str = "minecraft:bucket";
const TUNER: &str = "railcraft:whistle_tuner";
/// The original's `locomotive.steam.whistle` event (gen_sounds.py).
const WHISTLE: &str = "railcraft:locomotive.steam.whistle";
const BUCKET_MB: f32 = 1000.0;
const STACK: u32 = 64;
/// The custom-data keys the colours and whistle pitch ride on a dropped or placed item
/// (`EntityLocomotive#getCartItem`: nothing else of the locomotive goes into the item).
const PRIMARY: &str = "primary";
const SECONDARY: &str = "secondary";
const PITCH: &str = "pitch";

static LOCO: AttachmentType<Loco> = AttachmentType {
    namespace: "railcraft",
    name: "locomotive",
    default: Loco::default,
    codec: Some(AttachmentCodec {
        encode: |loco| {
            let mut nbt = Compound::default();
            rekkit_hooks::machine::store(&mut nbt, loco);
            Ok(nbt)
        },
        decode: |nbt| rekkit_hooks::machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

/// A locomotive seen last tick: where it was, so a break can give back its item and state.
struct Gone {
    uuid: u128,
    level: LevelRef,
    /// The game time it last ticked at.
    time: i64,
    pos: [f64; 3],
    /// The sideways speed it set off with into the next tick.
    velocity: [f64; 2],
    loco: Loco,
}

static GONE: Mutex<Vec<Gone>> = Mutex::new(Vec::new());

fn held_by(host: &mut dyn ServerHost, cart: EntityRef) -> Option<Loco> {
    let mut loco = LOCO
        .get_existing(host, Holder::Entity(cart.id()))
        .ok()
        .flatten()?;
    loco.migrate();
    Some(loco)
}

/// Applies `f` to a locomotive's state and keeps it. None for a cart that is not a locomotive.
fn change<R>(
    host: &mut dyn ServerHost,
    cart: EntityRef,
    f: impl FnOnce(&mut Loco) -> R,
) -> Option<R> {
    let holder = Holder::Entity(cart.id());
    let mut loco = LOCO.get_existing(host, holder).ok().flatten()?;
    loco.migrate();
    let out = f(&mut loco);
    if let Err(error) = LOCO.set(host, holder, loco) {
        log::error!("a locomotive's state was not saved: {error:?}");
    }
    Some(out)
}

fn rows(host: &mut dyn ServerHost) -> Vec<(EntityRef, Loco)> {
    match host.query(&LOCO) {
        Ok(batch) => batch
            .iter()
            .filter_map(|row| {
                let row = row.ok()?;
                match row.holder {
                    AttachmentHolder::Entity(entity) => Some((entity, row.value.clone())),
                    _ => None,
                }
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// The burn time of a solid fuel item, None when it does not burn.
pub(super) fn burn_of(game: &Game, id: &str) -> Option<f32> {
    let key = game.key(id)?;
    let time = game.host.item_burn_time(key)?;
    (time > 0).then_some(time as f32)
}

/// The burn, the go juice and the drive of every locomotive in the level, once per game time each: the engine tells
/// a level's tick for the server's part and again for each region's, and the time stands still in a frozen game.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let carts = rows(host);
    // TEMP-DEBUG
    if let Err(error) = host.query(&LOCO) {
        log::warn!("TEMP loco query: {error:?}");
    }
    for (cart, _) in &carts {
        log::warn!("TEMP loco {:?} uuid {:?} pos {:?} level {:?} tick {:?} v {:?}", cart.id(), cart.uuid(host).is_some(), cart.position(&*host), cart.level(&*host), level, cart.velocity(&*host));
    }
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let time = game.game_time();
    let clock = time as u32;
    let mut now = Vec::new();
    for (cart, mut loco) in carts {
        let (Some(uuid), Some(pos)) = (cart.uuid(game.host), cart.position(&*game.host)) else {
            continue;
        };
        if cart.level(&*game.host) != Some(level) {
            continue;
        }
        let last = {
            let gone = GONE.lock().unwrap_or_else(PoisonError::into_inner);
            gone.iter()
                .find(|old| old.uuid == uuid && old.level == level)
                .map(|old| (old.time, old.velocity))
        };
        if last.is_some_and(|(at, _)| at == time) {
            continue;
        }
        let before = loco.clone();
        loco.migrate();
        feed(&game, &mut loco, game.game_time() % 8 == 0);
        // The burn slot burns one item at a time (`EntityLocomotiveSteam#addSolidFuel`).
        let (fuel_id, count) = loco.slots[BURN].clone().unwrap_or_default();
        let value = burn_of(&game, &fuel_id);
        let mut taken = 0;
        let mut fuel = || -> Option<f32> {
            let value = value?;
            (taken < count).then(|| {
                taken += 1;
                value
            })
        };
        let locked = loco.is_locked();
        loco.tick(clock, locked, &mut fuel);
        if taken > 0 {
            loco.slots[BURN] = (count > taken).then(|| (fuel_id, count - taken));
        }

        let [vx, _, vz] = cart.velocity(&*game.host).unwrap_or([0.0; 3]);
        let [yaw, pitch] = cart.rotation(&*game.host).unwrap_or([0.0; 2]);
        let high_speed = super::carts::data(game.host, cart).high_speed;
        if let Some(turned) = loco.turned_when_shut([vx, vz], yaw) {
            cart.set_rotation(game.host, turned, pitch);
        }
        let [x, z] = loco.drive([vx, vz], yaw, high_speed, locked);
        // The engine stops a cart dead against a mob before this runs: the speed it set off with is the hit's.
        let set_off = last.map(|(_, velocity)| velocity);
        let blow = set_off.filter(|_| !hits([x, z])).unwrap_or([x, z]);
        let cleared = road_kill(&mut game, cart, pos, blow);
        let [x, z] = if cleared { blow } else { [x, z] };
        let _ = cart.set_velocity(game.host, [x, 0.0, z]);

        if loco != before {
            change(game.host, cart, |kept| *kept = loco.clone());
        }
        now.push(Gone {
            uuid,
            level,
            time,
            pos,
            velocity: [x, z],
            loco,
        });
    }
    let mut gone = GONE.lock().unwrap_or_else(PoisonError::into_inner);
    // Another region's locomotives of this tick stay; one not seen for a tick is gone.
    gone.retain(|old| {
        !now.iter().any(|new| new.uuid == old.uuid)
            && (old.level != level || (time - old.time).abs() <= 1)
    });
    gone.extend(now);
}

/// `EntityLocomotive#applyEntityCollision`'s road kill: while the cart moves, a living thing in its box takes the
/// hit, except its own rider, anything riding a minecart, and anything with 100 or more max health. A player in
/// overalls takes less, and the overalls lose 5 durability. True when something was hit and all of it died, so the
/// way is clear.
fn road_kill(game: &mut Game, cart: EntityRef, pos: [f64; 3], velocity: [f64; 2]) -> bool {
    if !hits(velocity) {
        return false;
    }
    let low = [pos[0] - 0.69, pos[1], pos[2] - 0.69];
    let high = [pos[0] + 0.69, pos[1] + 0.7, pos[2] + 0.69];
    let Some(near) = game.level.entities_in(&*game.host, low, high) else {
        return false;
    };
    let (mut hit, mut standing) = (false, false);
    let riders = cart.passengers(&*game.host).unwrap_or_default();
    for entity in near {
        if riders.iter().any(|rider| rider.id() == entity.id())
            || entity.is_alive(&*game.host) != Some(true)
        {
            continue;
        }
        let Some(living) = game.host.living(entity) else {
            continue;
        };
        let riding_cart = entity
            .vehicle(&*game.host)
            .is_some_and(|vehicle| game.host.minecart(vehicle).is_some());
        if riding_cart
            || living
                .max_health(&*game.host)
                .is_none_or(|max| max >= 100.0)
        {
            continue;
        }
        let is_player = entity
            .kind(&*game.host)
            .is_some_and(|kind| kind.id(&*game.host) == "minecraft:player");
        let overalls = is_player
            && living
                .equipment(&*game.host, EquipmentSlot::Legs)
                .is_some_and(|pants| game.item_id(pants.item()) == OVERALLS);
        if overalls {
            living.hurt_and_break(game.host, EquipmentSlot::Legs, 5);
        }
        let damage = road_kill_damage(overalls);
        let roll = game
            .level
            .with_random(game.host, |random| random.next_int_bound(5))
            .and_then(Result::ok)
            .unwrap_or(0);
        let _ = entity.hurt(
            game.host,
            &format!("railcraft:train_{}", roll + 1),
            damage,
            Some(cart),
            Some(cart),
        );
        hit = true;
        standing |= entity.is_alive(&*game.host) == Some(true);
    }
    hit && !standing
}

/// The server stopped: nothing is carried over to the next world.
pub fn stopped() {
    GONE.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// An item joins the level: a minecart item where one of our locomotives was last tick is its drop, so it is
/// replaced by our item carrying the locomotive's state. True when the join is cancelled.
pub fn joined(host: &mut dyn ServerHost, entity: u32) -> bool {
    let Some(item_entity) = host.entity(entity) else {
        return false;
    };
    let Some(item) = host.item_entity(item_entity) else {
        return false;
    };
    let Some(lying) = item.stack(&*host) else {
        return false;
    };
    let Some(pos) = item_entity.position(&*host) else {
        return false;
    };
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    if game.stack(&lying).item != MINECART {
        return false;
    }
    let mut gone = GONE.lock().unwrap_or_else(PoisonError::into_inner);
    let near = |g: &Gone| {
        (g.pos[0] - pos[0]).hypot(g.pos[2] - pos[2]) < 2.5 && (g.pos[1] - pos[1]).abs() < 2.5
    };
    let found = gone
        .iter()
        .enumerate()
        .filter(|(_, g)| near(g) && game.host.entity_by_uuid(EntityUuid(g.uuid)).is_none())
        .min_by(|(_, a), (_, b)| {
            let da = (a.pos[0] - pos[0]).hypot(a.pos[2] - pos[2]);
            let db = (b.pos[0] - pos[0]).hypot(b.pos[2] - pos[2]);
            da.total_cmp(&db)
        })
        .map(|(index, _)| index);
    let Some(index) = found else {
        return false;
    };
    let old = gone.remove(index);
    drop(gone);
    let Some(mut engine) = game.engine(&Stack {
        item: ITEM.into(),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return false;
    };
    let entries = HashMap::from([
        (PRIMARY.into(), old.loco.primary.to_string()),
        (SECONDARY.into(), old.loco.secondary.to_string()),
        (PITCH.into(), old.loco.whistle_pitch.to_string()),
    ]);
    bridge::set_custom_data(&mut engine, &entries, None);
    let dropped = game.stack(&engine);
    game.pop_resource(old.pos.map(|v| v.floor() as i32), dropped);
    true
}

/// The item used on a rail: the minecart is summoned there with the state the item carries, then the item
/// is used up.
pub struct Placer {
    shown: BlockKey,
}

#[mod_api::horizon_part]
impl ItemPart for Placer {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        place(host, self, event)
    }
}

fn place(
    host: &mut dyn ServerHost,
    placer: &Placer,
    event: &UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let pos = event.pos;
    if !super::cart_kinds::is_rail(&game.native_block(pos)) {
        return None;
    }
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.0625,
        f64::from(pos[2]) + 0.5,
    ];
    let dimension = game.host.dimension();
    // Summoned before anything is used, so a failed summon takes nothing from the player.
    let entity = game
        .host
        .summon(dimension, MINECART, at, Compound::default())?;
    let cart = game.host.entity(entity)?;
    let minecart = game.host.minecart(cart);
    let shown = game.host.block_state_default(placer.shown);
    let (Some(shown), Some(minecart)) = (shown, minecart) else {
        cart.discard(game.host);
        return None;
    };
    if !minecart.set_custom_display_block(game.host, Some(shown)) {
        cart.discard(game.host);
        return None;
    }
    let entries = bridge::custom_data(event.stack);
    let loco = Loco {
        primary: entries
            .get(PRIMARY)
            .and_then(|text| text.parse().ok())
            .unwrap_or(0),
        secondary: entries
            .get(SECONDARY)
            .and_then(|text| text.parse().ok())
            .unwrap_or(0),
        whistle_pitch: entries
            .get(PITCH)
            .and_then(|text| text.parse().ok())
            .unwrap_or(1.0),
        ..Loco::default()
    };
    if let Err(error) = LOCO.set(game.host, Holder::Entity(cart.id()), loco) {
        log::error!("a locomotive's state was not saved: {error:?}");
    }
    if !game.is_creative() {
        game.consume_held();
    }
    Some(InteractionResult::Success)
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(ITEM);
    let shown = r.block_key(SHOWN);
    r.item_part(key, Placer { shown });
}

/// A click on a locomotive: a whistle tuner sets a new pitch and whistles, a water bucket fills the water
/// tank, a burnable item goes into its fuel (one stack of 64).
pub fn interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    let cart = host.entity(event.entity as u32)?;
    let mut loco = held_by(host, cart)?;
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, event.stack);
    let held = game.held().map(|stack| stack.item.clone());
    match held.as_deref() {
        Some(TUNER) => {
            let at = cart.position(&*game.host)?;
            let clock = game.game_time() as f32;
            loco.whistle_pitch = 0.5 + (clock * 0.618).fract();
            if loco.whistle() {
                game.play_sound(WHISTLE, at, 1.0, loco.whistle_pitch);
            }
            change(game.host, cart, |kept| *kept = loco)?;
        }
        Some(WATER_BUCKET) => {
            if !loco.fill_water(BUCKET_MB) {
                return None;
            }
            change(game.host, cart, |kept| *kept = loco)?;
            game.set_held(&Stack {
                item: BUCKET.into(),
                count: 1,
                damage: 0,
                extra: None,
            });
        }
        // Any other click opens the locomotive's screen (`EntityLocomotiveSteam#doInteract`).
        _ => return super::cart_menus::open(game.host, cart, player),
    }
    Some(InteractionResult::Success)
}

/// Slots of a locomotive, as the Java's.
const BURN: usize = 2;
const WATER_IN: usize = 0;
const WATER_OUT: usize = 1;

/// Moves one item from slot `from` into slot `to` when `to` takes it (`InvTools.moveOneItem`). True if it moved.
fn move_one(loco: &mut Loco, from: usize, to: usize, accept: impl Fn(&str) -> bool) -> bool {
    let Some((id, count)) = loco.slots[from].clone() else {
        return false;
    };
    if !accept(&id) {
        return false;
    }
    let placed = match loco.slots[to].clone() {
        None => (id.clone(), 1),
        Some((held, n)) if held == id && n < STACK => (id.clone(), n + 1),
        Some(_) => return false,
    };
    loco.slots[to] = Some(placed);
    loco.slots[from] = (count > 1).then(|| (id, count - 1));
    true
}

/// The Java's per-tick moves: one fuel item from the first fuel slot that has one into the burn slot, an empty
/// bucket out of the burn slot, and a water bucket from slot 0 into the tank (`processContainers`).
fn feed(game: &Game, loco: &mut Loco, drink: bool) {
    for from in 3..6 {
        if move_one(loco, from, BURN, |id| burn_of(game, id).is_some()) {
            break;
        }
    }
    move_one(loco, BURN, WATER_OUT, |id| id == BUCKET);
    let Some((id, count)) = loco.slots[WATER_IN].clone().filter(|_| drink) else {
        return;
    };
    let out_takes = match &loco.slots[WATER_OUT] {
        None => true,
        Some((held, n)) => held == BUCKET && *n < STACK,
    };
    if id == WATER_BUCKET && out_takes && loco.fill_water(BUCKET_MB) {
        loco.slots[WATER_IN] = (count > 1).then(|| (id, count - 1));
        let n = loco.slots[WATER_OUT].as_ref().map_or(0, |(_, n)| *n);
        loco.slots[WATER_OUT] = Some((BUCKET.to_string(), n + 1));
    }
}

/// What a steam locomotive's screen shows: the steam, water and heat bars in pixels, the flame in 12ths, then
/// the mode and speed as their positions in `Mode::ALL` and `Speed::ALL`.
pub fn shown(host: &mut dyn ServerHost, cart: EntityRef) -> Option<Vec<i32>> {
    let loco = held_by(host, cart)?;
    let game = Game::new(host)?;
    let per_item = loco
        .slots
        .get(BURN)
        .cloned()
        .flatten()
        .and_then(|(id, _)| burn_of(&game, &id))
        .unwrap_or(0.0);
    let flame = if per_item > 0.0 {
        (loco.burn * 12.0 / per_item).min(12.0)
    } else {
        0.0
    };
    Some(vec![
        (loco.steam / STEAM_MB * 47.0) as i32,
        (loco.water / WATER_MB * 47.0) as i32,
        (loco.heat / HEAT_MAX * 43.0) as i32,
        flame as i32,
        Mode::ALL
            .iter()
            .position(|mode| *mode == loco.mode)
            .unwrap_or(0) as i32,
        Speed::ALL
            .iter()
            .position(|speed| *speed == loco.speed)
            .unwrap_or(0) as i32,
    ])
}

/// What a locomotive's slot `n` holds, for the menu.
pub fn slot(host: &mut dyn ServerHost, cart: EntityRef, n: usize) -> Option<(String, u32)> {
    held_by(host, cart)?.slots.get(n).cloned().flatten()
}

/// Sets a locomotive's slot `n` (None or a zero count empties it), for the menu.
pub fn set_slot(
    host: &mut dyn ServerHost,
    cart: EntityRef,
    n: usize,
    value: Option<(String, u32)>,
) {
    let _ = change(host, cart, |loco| {
        if let Some(cell) = loco.slots.get_mut(n) {
            *cell = value.filter(|(_, count)| *count > 0);
        }
    });
}

/// Whether the cart is a locomotive.
pub fn is_locomotive(host: &mut dyn ServerHost, cart: EntityRef) -> bool {
    held_by(host, cart).is_some()
}

/// The primary and secondary colours of a locomotive, which a detector matches.
pub fn colours(host: &mut dyn ServerHost, cart: EntityRef) -> Option<(u8, u8)> {
    held_by(host, cart).map(|loco| (loco.primary, loco.secondary))
}

/// A lockdown track holds the locomotive.
pub fn lock(game: &mut Game, cart: EntityRef) {
    change(game.host, cart, |loco| loco.lock());
}

/// A track's wish: the locomotive's mode is set. `TrackLocomotive` sends it when powered.
pub fn set_mode(game: &mut Game, cart: EntityRef, mode: Mode) {
    change(game.host, cart, |loco| loco.mode = mode);
}

/// A track's wish: the locomotive's speed cap is set. `TrackLimiter` sends it when powered.
pub fn set_speed(game: &mut Game, cart: EntityRef, speed: Speed) {
    change(game.host, cart, |loco| loco.speed = speed);
}

/// A track's wish: the locomotive idles for a while (`TrackSpeed` slowing, `TrackLocomotive` high speed).
pub fn force_idle(game: &mut Game, cart: EntityRef, ticks: u32) {
    change(game.host, cart, |loco| loco.force_idle(ticks));
}

/// A track's wish: the whistle sounds unless it is still counting down (`TrackWhistle`).
pub fn whistle(game: &mut Game, cart: EntityRef) {
    let Some(at) = cart.position(&*game.host) else {
        return;
    };
    let pitch = change(game.host, cart, |loco| {
        loco.whistle().then_some(loco.whistle_pitch)
    })
    .flatten();
    if let Some(pitch) = pitch {
        game.play_sound(WHISTLE, at, 1.0, pitch);
    }
}

/// A boost click on a locomotive reverses it (`IDirectionalCart`, `CrowbarHandler`): the crowbar's handler
/// calls this instead of boosting.
pub fn reverse(game: &mut Game, cart: EntityRef) {
    let Some(mut loco) = held_by(game.host, cart) else {
        return;
    };
    let velocity = cart
        .velocity(&*game.host)
        .map_or([0.0; 2], |v| [v[0], v[2]]);
    let yaw = cart.rotation(&*game.host).map_or(0.0, |r| r[0]);
    let (velocity, yaw) = loco.reverse(velocity, yaw);
    cart.set_rotation(game.host, yaw, 0.0);
    let _ = cart.set_velocity(game.host, [velocity[0], 0.0, velocity[1]]);
    change(game.host, cart, |kept| *kept = loco);
}
