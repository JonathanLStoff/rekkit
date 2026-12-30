//! The plates on the engine. The rules are in `thermal::plate`; this file keeps each plate's
//! settings in its block entity, acts on the entities on it, and keeps the teleport plates and the
//! waits of the entities on them in memory.

use std::collections::HashMap;
use std::sync::Mutex;

use ::serde::{Deserialize, Serialize};
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::page::Page;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore};
use rekkit_hooks::{Entity, Game, Stack, bridge, game, machine};
use thermal::machine::Redstone;
use thermal::plate::{self, AIMS, POWERED};
use thermal::tesseract::{Access, MAX_FREQUENCY};
use thermal::tool;

use super::friends::{allowed, owner_of};
use super::names::{self, Did, Named};
use super::screens::{TAB_WIDTH, inside, tab, tab_rect};
use super::tools::{set_entry, stored};

const NS: &str = "thermal_rustpansion:";
const TELEPORT: &str = "thermal_rustpansion:plate_teleport";
const AIR_SIGNAL: &str = "thermal_rustpansion:air_signal";
const AIR_FORCE: &str = "thermal_rustpansion:air_force";
/// The custom data entry a broken powered plate keeps its RF under.
const KEPT: &str = "plate_energy";
const DIM: &str = "Dim";
/// The item's charge, as `tools.rs` keeps it.
const ENERGY: &str = "energy";
const ENDER_SOUND: &str = "minecraft:entity.enderman.teleport";
const CHARGE_RATE: u64 = 1000;
const WAIT: u32 = 130;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Frame,
    Signal,
    Impulse,
    Translocate,
    Charge,
    Excursion,
    Teleport,
}

impl Kind {
    const ALL: [Self; 7] = [
        Self::Frame,
        Self::Signal,
        Self::Impulse,
        Self::Translocate,
        Self::Charge,
        Self::Excursion,
        Self::Teleport,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Frame => "plate_frame",
            Self::Signal => "plate_signal",
            Self::Impulse => "plate_impulse",
            Self::Translocate => "plate_translocate",
            Self::Charge => "plate_charge",
            Self::Excursion => "plate_excursion",
            Self::Teleport => "plate_teleport",
        }
    }

    const fn title(self) -> &'static str {
        match self {
            Self::Frame => "Plate Frame",
            Self::Signal => "Signalum Plate",
            Self::Impulse => "Impulse Plate",
            Self::Translocate => "Translocation Plate",
            Self::Charge => "Charge Plate",
            Self::Excursion => "Excursion Plate",
            Self::Teleport => "Teleportation Plate",
        }
    }

    const fn aimed(self) -> bool {
        matches!(self, Self::Signal | Self::Impulse | Self::Translocate)
    }

    /// RF capacity and the most one push gives; 0 for a plate without a buffer.
    const fn buffer(self) -> (u64, u64) {
        match self {
            Self::Charge => (80_000, 1000),
            Self::Excursion => (200_000, 200_000),
            Self::Teleport => (2_000_000, 2_000_000),
            _ => (0, 0),
        }
    }

    const fn max_distance(self) -> i32 {
        match self {
            Self::Signal => 15,
            Self::Translocate => 16,
            _ => 25,
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Plate {
    distance: i32,
    intensity: i32,
    duration: i32,
    angle: i32,
    /// Signal: 0 anything, 1 living, 2 players, 3 monsters.
    mode: i32,
    redstone: Redstone,
    charge_items: bool,
    energy: u64,
    /// Excursion: the beam's length, whether it pulls, and whether it must be rechecked.
    beam: i32,
    pull: bool,
    check: bool,
    frequency: Option<u16>,
    destination: Option<u16>,
    /// The name its own channel has in the lists of the other plates.
    name: String,
    owner: String,
    access: Option<Access>,
}

impl Plate {
    fn fresh(kind: Kind) -> Self {
        Self {
            distance: match kind {
                Kind::Signal => 15,
                Kind::Translocate => 16,
                _ => 24,
            },
            intensity: if kind == Kind::Signal { 15 } else { 10 },
            duration: 20,
            charge_items: true,
            ..Self::default()
        }
    }

    fn load(nbt: &Compound, kind: Kind) -> Self {
        machine::load(nbt).unwrap_or_else(|| Self::fresh(kind))
    }

    fn access(&self) -> Access {
        self.access.unwrap_or(Access::Public)
    }

    /// Whose channels it takes part in: everyone's (empty) when public, else its owner's.
    fn party(&self) -> &str {
        if self.access().is_public() {
            ""
        } else {
            &self.owner
        }
    }

    /// A channel among those it takes part in.
    fn net(&self, channel: u16) -> Net {
        (self.party().to_string(), channel)
    }

    /// Its own channel and that channel's name.
    fn station(&self) -> Option<(Net, String)> {
        self.frequency.map(|c| (self.net(c), self.name.clone()))
    }
}

type Pos = (String, [i32; 3]);
/// A channel, and the owner whose plates use it.
type Net = (String, u16);
/// The save's file of the teleport plates that have a channel.
const FILE: &str = "teleport_plates.json";

struct Wait {
    count: u32,
    at: [f64; 3],
    seen: i64,
    rest_until: i64,
}

#[derive(Default)]
struct Teleports {
    /// The channel of each plate that has one and its name, kept with the save: a plate is found before its chunk
    /// loads.
    plates: HashMap<Pos, (Net, String)>,
    unsaved: bool,
    waits: HashMap<u32, Wait>,
}

impl Teleports {
    fn note(&mut self, at: &Pos, station: Option<(Net, String)>) {
        if self.plates.get(at) != station.as_ref() {
            match station {
                Some(station) => self.plates.insert(at.clone(), station),
                None => self.plates.remove(at),
            };
            self.unsaved = true;
        }
    }

    /// Another plate than `me` on this channel.
    fn find(&self, me: &Pos, net: &Net) -> Option<Pos> {
        let mut found = self
            .plates
            .iter()
            .filter(|(at, (own, _))| *at != me && own == net);
        found.next().map(|(at, _)| at.clone())
    }

    fn read(host: &dyn ServerHost) -> Self {
        let plates: Vec<(Pos, (Net, String))> = super::read_saved(host, FILE);
        Self {
            plates: plates.into_iter().collect(),
            ..Self::default()
        }
    }

    fn save(&mut self, host: &dyn ServerHost) {
        if std::mem::take(&mut self.unsaved) {
            super::write_saved(host, FILE, &self.plates.iter().collect::<Vec<_>>());
        }
    }
}

static TELEPORTS: Mutex<Option<Teleports>> = Mutex::new(None);

fn teleports<R>(host: &dyn ServerHost, f: impl FnOnce(&mut Teleports) -> R) -> Option<R> {
    let mut guard = TELEPORTS.lock().ok()?;
    Some(f(guard.get_or_insert_with(|| Teleports::read(host))))
}

/// Saves the teleport plates while the world is still open.
pub fn stopping(host: &dyn ServerHost) {
    if let Ok(mut guard) = TELEPORTS.lock()
        && let Some(t) = guard.as_mut()
    {
        t.save(host);
    }
}

/// Forgets the loaded teleport plates and waits.
pub fn stopped() {
    if let Ok(mut guard) = TELEPORTS.lock() {
        *guard = None;
    }
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

fn centre(pos: [i32; 3], y: f64) -> [f64; 3] {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + y,
        f64::from(pos[2]) + 0.5,
    ]
}

/// The plate's direction in its own frame, and the side it lies on.
fn lie(game: &Game, pos: [i32; 3], kind: Kind) -> (u8, u8) {
    let facing = game
        .native_block_property(pos, "facing")
        .unwrap_or_default();
    let direction = if kind.aimed() {
        let aim = game.native_block_property(pos, "aim").unwrap_or_default();
        AIMS.iter().position(|&a| a == aim).unwrap_or(1) as u8
    } else {
        POWERED
    };
    (plate::alignment(&facing), direction)
}

/// The entities on the plate: 1/16 in from the edges and 2/16 high, a whole block when powered.
fn touching(game: &mut Game, pos: [i32; 3], alignment: u8, direction: u8) -> Vec<EntityRef> {
    let height = if direction == POWERED { 1.0 } else { 0.125 };
    let away = plate::vector(alignment, 1, 1);
    let bound = |i: usize| match away[i] {
        0 => (0.0625, 0.9375),
        1 => (0.0, height),
        _ => (1.0 - height, 1.0),
    };
    let lo = std::array::from_fn(|i| f64::from(pos[i]) + bound(i).0);
    let hi = std::array::from_fn(|i| f64::from(pos[i]) + bound(i).1);
    game.level
        .entities_in(game.host, lo, hi)
        .unwrap_or_default()
}

fn player_of(game: &Game, entity: EntityRef) -> Option<PlayerRef> {
    let host: &dyn ServerHost = &*game.host;
    host.living(entity).and_then(|living| living.player(host))
}

/// Whether the plate's access lets this entity use it: anything on a public one, else its owner, the owner's
/// friends if it lets them, and what those threw.
fn may_use(game: &Game, plate: &Plate, entity: EntityRef) -> bool {
    if plate.access().is_public() {
        return true;
    }
    let who = match game.host.item_entity(entity) {
        Some(item) => item.owner(&*game.host),
        None => Some(entity),
    };
    who.and_then(|who| player_of(game, who))
        .is_some_and(|player| allowed(&*game.host, plate.access(), &plate.owner, player.uuid()))
}

/// Removes the signal the plate holds in the air, if it is still there.
fn drop_signal(game: &mut Game, pos: [i32; 3], plate: &Plate) {
    let (alignment, direction) = lie(game, pos, Kind::Signal);
    let at = add(pos, plate::vector(alignment, direction, plate.distance + 1));
    if game.native_block(at) == AIR_SIGNAL {
        game.set_block(at, "minecraft:air");
    }
}

/// What an air block is kept by: it removes itself when its plate is gone or `left` runs out.
#[derive(Serialize, Deserialize)]
struct Air {
    src: [i32; 3],
    from: String,
    left: i32,
}

fn hold_air(game: &mut Game, at: [i32; 3], src: [i32; 3], from: Kind, left: i32) {
    let air = Air {
        src,
        from: format!("{NS}{}", from.name()),
        left,
    };
    game.native_with_mod_block_entity(at, |entity| machine::store(&mut entity.nbt, &air));
}

fn free(game: &Game, at: [i32; 3]) -> bool {
    let state = game.level.block_state(&*game.host, at);
    state.and_then(|state| game.host.block_states().is_air(state)) == Some(true)
}

fn signal_tick(game: &mut Game, pos: [i32; 3], plate: &Plate) {
    let (alignment, direction) = lie(game, pos, Kind::Signal);
    let touched = touching(game, pos, alignment, direction)
        .into_iter()
        .any(|entity| match plate.mode {
            1 => game.host.living(entity).is_some(),
            2 => player_of(game, entity).is_some(),
            3 => entity.classification(game.host) == Some(MobCategory::Monster),
            _ => true,
        });
    if !touched {
        return;
    }
    let at = add(pos, plate::vector(alignment, direction, plate.distance + 1));
    let ours = game.native_block(at) == AIR_SIGNAL;
    if ours || free(game, at) {
        game.set_block_with(at, AIR_SIGNAL, &[("power", &plate.intensity.to_string())]);
        hold_air(game, at, pos, Kind::Signal, plate.duration);
    }
}

fn impulse_tick(game: &mut Game, pos: [i32; 3], plate: &Plate) {
    if plate.intensity == 0 {
        return;
    }
    let (alignment, direction) = lie(game, pos, Kind::Impulse);
    let push = plate::impulse_push(alignment, direction, plate.intensity, plate.angle);
    if direction < 2 && alignment == 0 {
        soften(game, pos);
    }
    for entity in touching(game, pos, alignment, direction) {
        let Some(speed) = entity.velocity(game.host) else {
            continue;
        };
        let next = plate::pushed(speed, push);
        match player_of(game, entity) {
            Some(player) => {
                player.set_velocity(game.host, next);
            }
            None => {
                entity.set_velocity(game.host, next);
            }
        }
        if direction < 2 && alignment == 0 {
            entity.reset_fall_distance(game.host);
        }
    }
}

/// What lands on the plate in its next tick lands softly: an entity falls and is hurt before the plate sees it.
fn soften(game: &mut Game, pos: [i32; 3]) {
    // Nothing falls faster than 4 blocks a tick.
    let [x, y, z] = pos.map(f64::from);
    let falling = game
        .level
        .entities_in(
            game.host,
            [x + 0.0625, y, z + 0.0625],
            [x + 0.9375, y + 4.0, z + 0.9375],
        )
        .unwrap_or_default();
    for entity in falling {
        let (Some(at), Some(speed)) = (entity.position(&*game.host), entity.velocity(game.host))
        else {
            continue;
        };
        let lands = speed[1] < 0.0 && at[1] + speed[1] <= y + 0.125;
        if lands && (pos[1] + 1..=at[1].floor() as i32).all(|y| free(game, [pos[0], y, pos[2]])) {
            entity.reset_fall_distance(game.host);
        }
    }
}

fn translocate_tick(game: &mut Game, pos: [i32; 3], plate: &Plate) {
    if !plate.redstone.allows(game.native_neighbor_signal(pos) > 0) {
        return;
    }
    let (alignment, direction) = lie(game, pos, Kind::Translocate);
    let touched = touching(game, pos, alignment, direction);
    if touched.is_empty() {
        return;
    }
    let block = add(pos, plate::vector(alignment, direction, plate.distance));
    // The original asks for a solid material (glass and slabs too): here, a block something can stand against.
    let state = game.level.block_state(&*game.host, block);
    let shape = state.and_then(|state| game.host.block_states().collision(state));
    let open = match &shape {
        Some(StateCollision::Fixed(boxes) | StateCollision::Contextual(boxes)) => boxes.is_empty(),
        _ => false,
    };
    if !open {
        return;
    }
    let away = plate::vector(alignment, direction, plate.distance);
    for entity in touched {
        let Some(from) = entity.position(&*game.host) else {
            continue;
        };
        let kind = entity.kind(&*game.host).map(|k| k.id(&*game.host));
        // Living things, boats and minecarts go to the middle of the block, the rest keep their place in it.
        let middle = game.host.living(entity).is_some()
            || kind.is_some_and(|k| {
                k.ends_with("boat") || k.ends_with("raft") || k.ends_with("minecart")
            });
        let target = if middle {
            centre(block, 0.125)
        } else {
            std::array::from_fn(|i| from[i] + f64::from(away[i]))
        };
        entity.teleport_to(game.host, target, None);
        if game.host.living(entity).is_some() {
            game.play_sound(ENDER_SOUND, from, 1.0, 1.0);
            game.play_sound(ENDER_SOUND, target, 1.0, 1.0);
        } else {
            game.play_sound(ENDER_SOUND, target, 0.5, 1.0);
        }
    }
}

/// Adds up to `offer` RF to one of this mod's items; returns what it took.
fn charge_ours(game: &mut Game, stack: &mut ItemStack, offer: u64) -> Option<u64> {
    let id = game.stack(stack).item;
    let rates = tool::rf_rates(id.strip_prefix(NS)?)?;
    let held = stored(stack);
    let take = tool::accepted(rates, held, offer);
    if take > 0 {
        set_entry(stack, ENERGY, (held + take).to_string());
    }
    Some(take)
}

fn charge_tick(game: &mut Game, pos: [i32; 3], plate: &mut Plate) {
    let mut left = plate.energy.min(CHARGE_RATE);
    if left == 0 {
        return;
    }
    let before = left;
    let (alignment, direction) = lie(game, pos, Kind::Charge);
    for entity in touching(game, pos, alignment, direction) {
        if !may_use(game, plate, entity) {
            continue;
        }
        if let Some(living) = game.host.living(entity) {
            for slot in [
                EquipmentSlot::MainHand,
                EquipmentSlot::Head,
                EquipmentSlot::Chest,
                EquipmentSlot::Legs,
                EquipmentSlot::Feet,
            ] {
                let Some(mut stack) = living.equipment(&*game.host, slot) else {
                    continue;
                };
                match charge_ours(game, &mut stack, left) {
                    Some(0) => {}
                    Some(take) => {
                        if living.set_equipment(game.host, slot, Some(stack)).is_ok() {
                            left -= take;
                        }
                    }
                    None => {
                        let place = ItemPlace::Equipment {
                            entity: entity.id(),
                            slot,
                        };
                        left -= charge_other(game.host, &place, left);
                    }
                }
            }
        } else if plate.charge_items
            && let Some(item) = game.host.item_entity(entity)
            && let Some(mut stack) = item.stack(&*game.host)
        {
            // shortcut: the item's age is not reset (the engine only reads it), upgrade when it can.
            match charge_ours(game, &mut stack, left) {
                Some(0) => {}
                Some(take) => {
                    if item.set_stack(game.host, stack).is_ok() {
                        left -= take;
                    }
                }
                None => {
                    let place = ItemPlace::ItemEntity { id: entity.id() };
                    left -= charge_other(game.host, &place, left);
                }
            }
        }
    }
    plate.energy -= before - left;
}

/// Adds up to `offer` RF to another mod's item; returns what it took.
fn charge_other(host: &mut dyn ServerHost, place: &ItemPlace, offer: u64) -> u64 {
    let Some(cap) = place.capability(host, &ITEM_ENERGY) else {
        return 0;
    };
    let offer = u32::try_from(offer).unwrap_or(u32::MAX);
    host.transaction(|host, tx| Ok::<u32, ()>(cap.insert(host, tx, offer)))
        .map_or(0, u64::from)
}

/// Rebuilds the beam: from the plate outwards through air (and blocks of no hardness), as far as
/// the RF and the distance let it, and removes what is left of the old one.
fn recheck(game: &mut Game, pos: [i32; 3], plate: &mut Plate, alignment: u8, push: &str) {
    let limit = i64::try_from(plate.energy).map_or(plate.distance, |e| {
        (e - 1).min(i64::from(plate.distance)) as i32
    });
    let mut len = 0;
    for i in 1..=limit {
        let at = add(pos, plate::vector(alignment, POWERED, i));
        if game.native_block(at) != AIR_FORCE && !free(game, at) {
            let state = game.level.block_state(&*game.host, at);
            let soft = state.and_then(|s| game.host.block_states().destroy_speed(s)) == Some(0.0);
            if !soft
                || game
                    .level
                    .destroy_block(game.host, at, true, None, false)
                    .is_err()
            {
                break;
            }
        }
        game.set_block_with(at, AIR_FORCE, &[("facing", push)]);
        hold_air(game, at, pos, Kind::Excursion, 40);
        len = i;
    }
    shorten(game, pos, alignment, len, plate.beam);
    plate.beam = len;
    plate.check = false;
}

fn shorten(game: &mut Game, pos: [i32; 3], alignment: u8, len: i32, old: i32) {
    for i in len + 1..=old {
        let at = add(pos, plate::vector(alignment, POWERED, i));
        if game.native_block(at) == AIR_FORCE {
            game.set_block(at, "minecraft:air");
        }
    }
}

fn excursion_tick(game: &mut Game, pos: [i32; 3], plate: &mut Plate) {
    let (alignment, _) = lie(game, pos, Kind::Excursion);
    let pull = !plate.redstone.allows(game.native_neighbor_signal(pos) > 0);
    let away = plate::vector(alignment, POWERED, 1);
    let way = if pull { away.map(|v| -v) } else { away };
    let empty = plate.energy == 0 && plate.beam > 0;
    if plate.check || empty || pull != plate.pull || plate.beam == 0 || game.game_time() % 32 == 0 {
        plate.pull = pull;
        let push = Side::ALL
            .iter()
            .position(|s| s.offset() == way)
            .map_or("up", |i| AIMS[i]);
        recheck(game, pos, plate, alignment, push);
    }
    plate.energy = plate.energy.saturating_sub(plate.beam.max(0) as u64);
    if plate.energy == 0 && plate.beam == 0 {
        return;
    }
    carry(game, pos, away, way, plate.beam);
}

/// `BlockAirForce.repositionEntity` for everything on the plate or in the beam.
fn carry(game: &mut Game, pos: [i32; 3], away: [i32; 3], way: [i32; 3], len: i32) {
    let end = add(pos, away.map(|v| v * len));
    let lo = std::array::from_fn(|i| f64::from(pos[i].min(end[i])));
    let hi = std::array::from_fn(|i| f64::from(pos[i].max(end[i]) + 1));
    let found = game
        .level
        .entities_in(game.host, lo, hi)
        .unwrap_or_default();
    for entity in found {
        let player = player_of(game, entity);
        if player.is_some_and(|p| p.abilities(&*game.host).is_some_and(|a| a.flying)) {
            continue;
        }
        let (Some(at), Some(speed)) = (entity.position(&*game.host), entity.velocity(game.host))
        else {
            continue;
        };
        let cell: [i32; 3] = std::array::from_fn(|i| {
            (at[i].floor() as i32).clamp(pos[i].min(end[i]), pos[i].max(end[i]))
        });
        let mut step: [f64; 3] = std::array::from_fn(|i| f64::from(way[i]) * 0.1);
        if speed[0].abs() <= 0.025 && speed[2].abs() <= 0.025 {
            for i in 0..3 {
                if way[i] == 0 {
                    let middle = f64::from(cell[i]) + if i == 1 { 0.1 } else { 0.5 };
                    step[i] += (middle - at[i]) / 20.0;
                }
            }
        }
        // The top of an upward beam holds what reaches it.
        let top = pos[1].max(end[1]);
        if way[1] > 0 && step[1] > 0.0 && (at[1] + step[1]).floor() as i32 > top {
            step[1] = 0.0;
        }
        entity.reset_fall_distance(game.host);
        entity.displace(game.host, step, MoveCause::SelfMovement);
        let still = [speed[0] * 0.5, 0.0, speed[2] * 0.5];
        match player {
            Some(player) => {
                player.set_velocity(game.host, still);
            }
            None => {
                entity.set_velocity(game.host, still);
            }
        }
    }
}

/// Forgets the plate at `at` if it went without a word (a strict `/fill`); true if it did.
fn gone(host: &mut dyn ServerHost, at: &Pos) -> bool {
    let gone = host.level(&at.0).is_some_and(|level| {
        let game = Game::at(host, level);
        game.is_loaded(at.1) && game.native_block(at.1) != TELEPORT
    });
    if gone {
        teleports(host, |t| t.note(at, None));
    }
    gone
}

/// Another plate than `me` on this channel.
fn on_channel(host: &mut dyn ServerHost, me: &Pos, net: &Net) -> Option<Pos> {
    loop {
        let found = teleports(host, |t| t.find(me, net)).flatten()?;
        if !gone(host, &found) {
            return Some(found);
        }
    }
}

/// The channels of `party`'s plates and their names.
fn stations(host: &mut dyn ServerHost, party: &str) -> Vec<Named> {
    let all = teleports(host, |t| {
        let all = t.plates.iter().filter(|(_, ((own, _), _))| own == party);
        let all = all.map(|(at, ((_, c), name))| (at.clone(), *c, name.clone()));
        all.collect::<Vec<_>>()
    });
    let all = all.unwrap_or_default().into_iter();
    let mut all: Vec<Named> = all
        .filter(|(at, ..)| !gone(host, at))
        .map(|(_, c, name)| (c, name))
        .collect();
    all.sort();
    all
}

fn names_key(party: &str) -> String {
    format!("plate {party}")
}

/// A press on the channel part of `player`'s screen: the check names the plate and gives it the first free channel,
/// the cross takes both away, the plus and the minus set and clear where it sends.
pub fn act(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    player: u128,
    did: Did,
    channel: Option<u16>,
    name: &str,
) {
    let mut game = Game::at(host, level);
    if !game.is_loaded(pos) || game.native_block(pos) != TELEPORT {
        return;
    }
    let plate = game.native_with_mod_block_entity(pos, |e| Plate::load(&e.nbt, Kind::Teleport));
    let Some(mut plate) = plate else {
        return;
    };
    if !allowed(host, plate.access(), &plate.owner, player) {
        return;
    }
    let taken = stations(host, plate.party());
    let has = |c: u16| taken.iter().any(|(other, _)| *other == c);
    match did {
        Did::Set if plate.frequency.is_none() && !name.is_empty() => {
            let Some(free) = (0..=MAX_FREQUENCY).find(|&c| !has(c)) else {
                return;
            };
            plate.frequency = Some(free);
            plate.name = name.to_string();
        }
        Did::Clear => {
            plate.frequency = None;
            plate.name.clear();
        }
        Did::Add if plate.destination.is_none() => match channel {
            Some(c) if has(c) && plate.frequency != Some(c) => plate.destination = channel,
            _ => return,
        },
        Did::Remove => plate.destination = None,
        _ => return,
    }
    Game::at(host, level).native_with_mod_block_entity(pos, |e| machine::store(&mut e.nbt, &plate));
    let me = (level.dimension_id().to_string(), pos);
    teleports(host, |t| t.note(&me, plate.station()));
    let list = stations(host, plate.party());
    names::changed(host, &names_key(plate.party()), &list);
}

fn teleport_tick(game: &mut Game, pos: [i32; 3], plate: &mut Plate) {
    let me = (game.level.dimension_id().to_string(), pos);
    teleports(&*game.host, |t| {
        t.note(&me, plate.station());
        t.save(&*game.host);
    });
    let Some(wanted) = plate.destination.map(|c| plate.net(c)) else {
        return;
    };
    let Some((dimension, at)) = on_channel(game.host, &me, &wanted) else {
        return;
    };
    if !plate.redstone.allows(game.native_neighbor_signal(pos) > 0) {
        return;
    }
    let (alignment, direction) = lie(game, pos, Kind::Teleport);
    let now = game.game_time();
    for entity in touching(game, pos, alignment, direction) {
        if !may_use(game, plate, entity) {
            continue;
        }
        let Some(here) = entity.position(&*game.host) else {
            continue;
        };
        let item = game.host.item_entity(entity).is_some();
        let ready = teleports(&*game.host, |t| {
            t.waits
                .retain(|_, w| w.seen + 200 > now || w.rest_until > now);
            let wait = t.waits.entry(entity.id()).or_insert(Wait {
                count: 0,
                at: here,
                seen: now,
                rest_until: 0,
            });
            let moved = (0..3).any(|i| (wait.at[i] - here[i]).abs() > 0.01);
            if moved || now - wait.seen > 1 {
                wait.count = 0;
            }
            wait.seen = now;
            wait.at = here;
            if now < wait.rest_until {
                // It rests until it has been off the plates for a while, so two linked plates do not swap it.
                wait.rest_until = now + i64::from(WAIT);
                return false;
            }
            wait.count += 1;
            item || wait.count >= WAIT
        });
        if ready != Some(true) {
            continue;
        }
        let kind = entity.kind(&*game.host).map(|k| k.id(&*game.host));
        let enderman = kind.is_some_and(|k| k == "minecraft:enderman");
        let price = plate::teleport_price(enderman, item, dimension != me.0);
        if plate.energy < price {
            continue;
        }
        let dest = centre(at, 0.2);
        if !entity.teleport_to_level(game.host, &dimension, dest, None) {
            continue;
        }
        plate.energy -= price;
        game.play_sound(ENDER_SOUND, here, 1.0, 1.0);
        teleports(&*game.host, |t| {
            if let Some(wait) = t.waits.get_mut(&entity.id()) {
                wait.count = 0;
                wait.rest_until = now + i64::from(WAIT);
            }
        });
    }
}

const SIZE: [f32; 2] = [176.0, 100.0];
const TELEPORT_SIZE: [f32; 2] = [176.0, 166.0];
const MODES: [&str; 4] = ["Anything", "Living", "Players", "Monsters"];
const ACCESS_NAMES: [&str; 3] = ["Public", "Friends", "Private"];
const REDSTONE_NAMES: [&str; 3] = ["Ignored", "High", "Low"];

fn size(kind: Kind) -> [f32; 2] {
    if kind == Kind::Teleport {
        TELEPORT_SIZE
    } else {
        SIZE
    }
}

/// Each screen's buttons. 0/1 distance, 2/3 intensity, 4/5 duration, 6/7 angle, 8 who, 9 redstone,
/// 10 dropped items, 21 access. The teleport plate's other parts are in `names.rs`.
fn buttons(kind: Kind) -> Vec<(i32, [f32; 4])> {
    let small = |id: i32, x: f32| (id, [x, 66.0, 14.0, 14.0]);
    let wide = [118.0, 66.0, 52.0, 14.0];
    match kind {
        Kind::Frame => Vec::new(),
        Kind::Signal => vec![
            small(0, 10.0),
            small(1, 26.0),
            small(2, 46.0),
            small(3, 62.0),
            small(4, 82.0),
            small(5, 98.0),
            (8, wide),
        ],
        Kind::Impulse => vec![
            small(2, 10.0),
            small(3, 26.0),
            small(6, 82.0),
            small(7, 98.0),
        ],
        Kind::Translocate => vec![small(0, 10.0), small(1, 26.0), (9, wide)],
        Kind::Charge => vec![
            (10, [120.0, 36.0, 20.0, 20.0]),
            (21, [84.0, 66.0, 86.0, 16.0]),
        ],
        Kind::Excursion => vec![small(0, 46.0), small(1, 62.0), (9, wide)],
        Kind::Teleport => vec![(9, tab_rect(0)), (21, tab_rect(1))],
    }
}

/// The screen's data ints: distance, intensity, duration, angle, who, redstone, dropped items, RF in
/// thousandths, channel + 1, destination + 1, access.
fn shown(kind: Kind, plate: &Plate) -> Vec<i32> {
    let (capacity, _) = kind.buffer();
    let full = plate.energy.saturating_mul(1000) / capacity.max(1);
    let channel = |c: Option<u16>| c.map_or(0, |c| i32::from(c) + 1);
    vec![
        plate.distance,
        plate.intensity,
        plate.duration,
        plate.angle,
        plate.mode,
        match plate.redstone {
            Redstone::Disabled => 0,
            Redstone::High => 1,
            Redstone::Low => 2,
        },
        i32::from(plate.charge_items),
        full as i32,
        channel(plate.frequency),
        channel(plate.destination),
        match plate.access() {
            Access::Public => 0,
            Access::Friends => 1,
            Access::Private => 2,
        },
    ]
}

fn paint(kind: Kind, draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let value = |i: usize| data.get(i).copied().unwrap_or(0);
    let size = size(kind);
    let texture = if kind == Kind::Teleport {
        "thermal_rustpansion:gui/plate_teleport"
    } else {
        "thermal_rustpansion:gui/plate"
    };
    let mut page = Page::new(draw, origin, texture, size);
    page.title(kind.title(), size[0], 6.0);
    let redstone = REDSTONE_NAMES[value(5).clamp(0, 2) as usize];
    let access = ACCESS_NAMES[value(10).clamp(0, 2) as usize];
    if kind == Kind::Teleport {
        tab(&mut page, &[("Redstone", redstone), ("Access", access)]);
    }
    for (id, rect) in buttons(kind) {
        match id {
            _ if kind == Kind::Teleport => {}
            0..=7 => {
                let u = if id % 2 == 0 { 176.0 } else { 190.0 };
                page.part([rect[0], rect[1]], [u, 0.0], [14.0, 14.0]);
            }
            8 => page.button(rect, MODES[value(4).clamp(0, 3) as usize]),
            9 => page.button(rect, redstone),
            10 => {
                let v = if value(6) != 0 { 42.0 } else { 62.0 };
                page.part([rect[0], rect[1]], [176.0, v], [20.0, 20.0]);
            }
            _ => page.button(rect, access),
        }
    }
    let labels: &[(usize, f32)] = match kind {
        Kind::Signal => &[(0, 16.0), (1, 52.0), (2, 88.0)],
        Kind::Impulse => &[(1, 16.0), (3, 88.0)],
        Kind::Translocate => &[(0, 16.0)],
        Kind::Excursion => &[(0, 52.0)],
        _ => &[],
    };
    for &(i, x) in labels {
        page.text(&value(i).to_string(), [x, 52.0], rekkit_hooks::page::LABEL);
    }
    if kind.buffer().0 > 0 {
        let at = match kind {
            Kind::Charge => [16.0, 25.0],
            Kind::Excursion => [8.0, 18.0],
            _ => [8.0, 8.0],
        };
        let height = if kind == Kind::Teleport { 30.0 } else { 42.0 };
        let fill = (height * value(7) as f32 / 1000.0).floor();
        page.fill([at[0] + 2.0, at[1] + height - fill, 8.0, fill], 0xFFC0_2020);
    }
}

/// A channel in the screen's data: the own one at 8, the destination at 9.
fn channel_at(data: &[i32], at: usize) -> Option<i32> {
    data.get(at).map(|n| n - 1).filter(|n| *n >= 0)
}

struct PlateMenu(Kind);

#[mod_api::horizon_part]
impl MenuPart for PlateMenu {
    /// The entity is out of the world during the call, so the change goes into the event's.
    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let (id, uuid) = (event.context.id, event.context.player);
        let kind = self.0;
        let Some(entity) = event.entity.as_deref_mut() else {
            return;
        };
        let mut p = Plate::load(&entity.nbt, kind);
        // A right click steps by 10 (ids + 100).
        let (id, big) = (id % 100, id >= 100);
        if !buttons(kind).iter().any(|&(b, _)| b == id) {
            return;
        }
        if !allowed(host, p.access(), &p.owner, uuid) {
            return;
        }
        let step = if id % 2 == 0 { -1 } else { 1 } * if big { 10 } else { 1 };
        match id {
            0 | 1 => p.distance = (p.distance + step).clamp(0, kind.max_distance()),
            2 | 3 => {
                let most = if kind == Kind::Signal { 15 } else { 35 };
                p.intensity = (p.intensity + step).clamp(0, most);
            }
            4 | 5 => p.duration = (p.duration + step).clamp(2, 40),
            6 | 7 => p.angle = (p.angle + step).clamp(-150, 600),
            8 => p.mode = (p.mode + 1) % 4,
            9 => p.redstone = p.redstone.next(),
            10 => p.charge_items = !p.charge_items,
            // Only a plate without channels changes who may use it.
            21 if (p.owner == owner_of(uuid) || p.owner.is_empty())
                && p.frequency.is_none()
                && p.destination.is_none() =>
            {
                p.owner = owner_of(uuid);
                p.access = Some(match p.access() {
                    Access::Public => Access::Friends,
                    Access::Friends => Access::Private,
                    Access::Private => Access::Public,
                });
                if kind == Kind::Teleport {
                    let list = stations(host, p.party());
                    names::show(host, uuid, names_key(p.party()), &list, None);
                }
            }
            _ => return,
        }
        p.check = true;
        machine::store(&mut entity.nbt, &p);
    }
}

/// The multimeter's sneaking click: opens a plate's settings. False for a block that has none.
pub fn open_config(game: &mut Game, pos: [i32; 3], player: u128) -> bool {
    let block = game.native_block(pos);
    let Some(name) = block.strip_prefix(NS) else {
        return false;
    };
    let Some(kind) = Kind::ALL
        .into_iter()
        .find(|k| *k != Kind::Frame && k.name() == name)
    else {
        return false;
    };
    let plate = game.native_with_mod_block_entity(pos, |e| Plate::load(&e.nbt, kind));
    let secured = plate
        .as_ref()
        .is_some_and(|plate| !allowed(&*game.host, plate.access(), &plate.owner, player));
    let Some(player) = game.host.player(player) else {
        return false;
    };
    if secured {
        let _ = player.tell(
            game.host,
            Text::literal("This block is secured by its owner."),
        );
        return true;
    }
    if !game.open_menu(pos, player) {
        return false;
    }
    if let (Kind::Teleport, Some(plate)) = (kind, plate) {
        let (host, uuid) = (&mut *game.host, player.uuid());
        let list = stations(host, plate.party());
        let opened = Some(plate.frequency);
        names::show(host, uuid, names_key(plate.party()), &list, opened);
    }
    true
}

struct Plates(Kind);

#[mod_api::horizon_part]
impl BlockPart for Plates {
    /// A wrench on the face the plate lies along steps its direction; other tools as everywhere.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let stack = click.stack?;
        let mut game = Game::new(host)?.with_player(click.player, Some(stack));
        let id = game.item_id(stack.item());
        if !super::tools::wrenches(&id) || game.is_sneaking() {
            return super::tools::tool_click(game.host, click);
        }
        if click.hand != Hand::Main {
            return None;
        }
        let pos = click.pos;
        let facing = game
            .native_block_property(pos, "facing")
            .unwrap_or_default();
        let top = AIMS
            .iter()
            .position(|&a| a == facing)
            .is_some_and(|i| Side::ALL[i].offset() == click.hit.face);
        if self.0.aimed() && top {
            if self.0 == Kind::Signal
                && let Some(plate) =
                    game.native_with_mod_block_entity(pos, |e| Plate::load(&e.nbt, Kind::Signal))
            {
                drop_signal(&mut game, pos, &plate);
            }
            let (_, direction) = lie(&game, pos, self.0);
            game.native_set_block_property(pos, "aim", AIMS[(usize::from(direction) + 1) % 6]);
        }
        // Answered even when nothing turns: the wrench's own turn would move the plate off its face.
        game.answer()
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let face = event.context.face.normal();
        let index = Side::ALL.iter().position(|s| s.offset() == face)?;
        let facing = AIMS[index];
        let mut state = event.state.with(&states, "facing", facing).ok()?;
        if self.0.aimed() {
            let alignment = plate::alignment(facing);
            let offset = event.context.hit.map(|v| v.rem_euclid(1.0) - 0.5);
            let aim = plate::click_direction(alignment, offset);
            state = state.with(&states, "aim", AIMS[usize::from(aim)]).ok()?;
        }
        Some(Some(state))
    }

    /// The owner is the placer; a powered plate's RF comes back from the item.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let energy = event.stack.and_then(|stack| {
            bridge::custom_data(stack)
                .get(KEPT)
                .and_then(|t| t.parse().ok())
        });
        let owner = event
            .placer
            .and_then(|placer| placer.uuid(host))
            .map(owner_of);
        let kind = self.0;
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                let mut plate = Plate::load(&entity.nbt, kind);
                plate.owner = owner.unwrap_or_default();
                plate.energy = energy.unwrap_or(0);
                machine::store(&mut entity.nbt, &plate);
            });
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Plates {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = self.0 != Kind::Frame;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let [width, height] = size(self.0);
        let tab = if self.0 == Kind::Teleport {
            TAB_WIDTH
        } else {
            0.0
        };
        Some(Screen {
            width: width + tab,
            height,
            // No player slots; at 0 they would lie over the buttons and take the clicks.
            inventory_x: -9999.0,
            inventory_y: -9999.0,
            own_labels: true,
            own_background: self.0 == Kind::Teleport,
            ..Screen::default()
        })
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if self.0 == Kind::Teleport {
            let [own, to] = [8, 9].map(|at| channel_at(event.data, at));
            if names::click(host, &names::PLATE, event.at, own, to) {
                return None;
            }
        }
        let (id, _) = buttons(self.0)
            .into_iter()
            .find(|(_, rect)| inside(*rect, event.at))?;
        Some(if event.right && id < 8 { id + 100 } else { id })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        paint(self.0, event.draw, event.origin, event.data);
        if self.0 == Kind::Teleport {
            let [own, to] = [8, 9].map(|at| channel_at(event.data, at));
            names::draw(host, event.draw, &names::PLATE, event.origin, own, to);
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = Game::new(host).map(|game| game.level) else {
            return;
        };
        let pos = event.pos;
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let mut plate = Plate::load(&entity.nbt, self.0);
        let mut game = Game::at(host, level);
        match self.0 {
            Kind::Frame => return,
            Kind::Signal => signal_tick(&mut game, pos, &plate),
            Kind::Impulse => impulse_tick(&mut game, pos, &plate),
            Kind::Translocate => translocate_tick(&mut game, pos, &plate),
            Kind::Charge => charge_tick(&mut game, pos, &mut plate),
            Kind::Excursion => excursion_tick(&mut game, pos, &mut plate),
            Kind::Teleport => teleport_tick(&mut game, pos, &mut plate),
        }
        machine::put(&mut entity.nbt, DIM, &level.dimension_id().to_string());
        machine::store(&mut entity.nbt, &plate);
        entity.data = shown(self.0, &plate);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() || self.0.buffer().0 == 0 {
            return;
        }
        let BlockPos { x, y, z } = event.pos;
        let dim = machine::get::<String>(&event.entity.nbt, DIM).unwrap_or_default();
        if let Ok(mut guard) = TELEPORTS.lock()
            && let Some(t) = guard.as_mut()
        {
            t.note(&(dim, [x, y, z]), None);
        }
        // One plate item with its RF; the loot table is empty.
        let block = format!("{NS}{}", self.0.name());
        let item = Stack {
            item: block.clone(),
            count: 1,
            damage: 0,
            extra: None,
        };
        if let Some(key) = game::known_key(&block)
            && let Some(mut made) = game::build(key, &item)
        {
            let energy = Plate::load(&event.entity.nbt, self.0).energy;
            if energy > 0 {
                let entry = HashMap::from([(KEPT.to_string(), energy.to_string())]);
                bridge::set_custom_data(&mut made, &entry, None);
            }
            event.drops.push(made);
        }
    }
}

struct RfPort {
    at: BlockSide,
    kind: Kind,
}

impl RfReceiver for RfPort {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        let (capacity, max_receive) = self.kind.buffer();
        let stored = Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |e| Plate::load(&e.nbt, self.kind).energy)
            .unwrap_or(0);
        RfStore {
            stored,
            capacity,
            max_receive,
            max_extract: 0,
        }
    }

    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        let (capacity, max_receive) = self.kind.buffer();
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |entity| {
                let mut plate = Plate::load(&entity.nbt, self.kind);
                let taken = rf
                    .min(max_receive)
                    .min(capacity.saturating_sub(plate.energy));
                if !simulate && taken > 0 {
                    plate.energy += taken;
                    machine::store(&mut entity.nbt, &plate);
                }
                taken
            })
            .unwrap_or(0)
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}

/// `air_signal` and `air_force`.
struct AirBlock;

#[mod_api::horizon_part]
impl BlockPart for AirBlock {
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    /// Only `air_signal` has the property.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if let Some(power) = level
            .state_property(event.state, "power")
            .and_then(|p| p.parse().ok())
        {
            event.signal = power;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AirBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let air = machine::load::<Air>(&entity.nbt)
            .filter(|air| air.left > 0 && game.native_block(air.src) == air.from);
        let Some(mut air) = air else {
            game.set_block(pos, "minecraft:air");
            return;
        };
        air.left -= 1;
        machine::store(&mut entity.nbt, &air);
        *event.entity = (*entity).clone();
    }
}

pub fn register(r: &mut dyn Registrar) {
    for kind in Kind::ALL {
        let name = kind.name();
        let id = format!("{NS}{name}");
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, Plates(kind)) {
            log::error!("{id}: {error:?}");
        }
        // The drop is built by key, which nothing else may have looked up yet.
        let item = r.item_key(&id);
        game::remember(&id, item);
        if kind.buffer().0 > 0 {
            r.block_entity_capability(&RF, &entity, move |_, at| {
                Some(Box::new(RfPort { at, kind }))
            });
        }
        if kind == Kind::Frame {
            continue;
        }
        let block = r.block_key(&id);
        r.block_container(
            &block,
            ModContainer {
                slots: 1,
                faces: std::array::from_fn(|_| Vec::new()),
                inputs: Vec::new(),
                outputs: Vec::new(),
                menu: Some(id.clone()),
            },
        );
        r.menu_part(&id, PlateMenu(kind));
    }
    let air = r
        .block_entity_type("plate_air")
        .blocks(&["air_signal", "air_force"])
        .build();
    if let Err(error) = r.block_entity_part(&air, AirBlock) {
        log::error!("{NS}plate_air: {error:?}");
    }
}
