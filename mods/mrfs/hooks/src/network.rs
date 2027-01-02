use mod_api::{Compound, LevelRef, Tag};
use rekkit_hooks::bridge;
use rekkit_hooks::component_text;
use rekkit_hooks::machine;
use rekkit_hooks::{Entity, Game, Stack};
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::sync::Mutex;

pub const ID: &str = "mrfs:id";
pub const STORED: &str = "mrfs:stored";
pub const CAPACITY: &str = "mrfs:capacity";
pub const RANGE: &str = "mrfs:range";
pub const POWER_CARD: &str = "mrfs:power_card";
pub const INFINITE_CARD: &str = "mrfs:infinite_power_card";
pub const INFINITE_FE: u64 = 10_000_000;

pub fn is_power_card(item: &str) -> bool {
    item == POWER_CARD || item == INFINITE_CARD
}
const CARD: &str = "mrfs:target";
const WINDOW: i64 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Capacitor,
    Extractor,
    Converter,
    Projector,
}

#[derive(Clone, Copy, Debug)]
struct Seen {
    level: LevelRef,
    pos: [i32; 3],
    kind: Kind,
    tick: i64,
}

static SEEN: Mutex<BTreeMap<i32, Seen>> = Mutex::new(BTreeMap::new());

pub fn to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

pub fn to_u64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

pub fn int(nbt: &Compound, key: &str) -> i64 {
    machine::get::<i64>(nbt, key).unwrap_or(0)
}

pub fn id_of(entity: &mut Entity) -> i32 {
    if let Some(id) = machine::get::<i32>(&entity.nbt, ID).filter(|id| *id != 0) {
        return id;
    }
    let id = fresh();
    machine::put(&mut entity.nbt, ID, &id);
    id
}

fn fresh() -> i32 {
    loop {
        let raw = RandomState::new().build_hasher().finish();
        let id = i32::try_from(raw & 0x7fff_ffff).unwrap_or(0);
        if id != 0 {
            return id;
        }
    }
}

pub fn here(game: &Game, pos: [i32; 3], id: i32, kind: Kind) {
    let tick = game.game_time();
    if let Ok(mut seen) = SEEN.lock() {
        seen.insert(
            id,
            Seen {
                level: game.level,
                pos,
                kind,
                tick,
            },
        );
    }
}

pub fn clear() {
    if let Ok(mut seen) = SEEN.lock() {
        seen.clear();
    }
}

fn locate(game: &Game, id: i32, kind: Kind) -> Option<[i32; 3]> {
    let seen = SEEN.lock().ok()?.get(&id).copied()?;
    let fresh = game.game_time() - seen.tick < WINDOW;
    (fresh && seen.kind == kind && seen.level == game.level && game.is_loaded(seen.pos))
        .then_some(seen.pos)
}

pub fn find(game: &Game, id: i32) -> Option<[i32; 3]> {
    let kind = SEEN.lock().ok()?.get(&id)?.kind;
    locate(game, id, kind)
}

fn capacitor_at(game: &Game, id: i32) -> Option<[i32; 3]> {
    locate(game, id, Kind::Capacitor)
}

pub fn reach(from: [i32; 3], to: [i32; 3], range: i64) -> bool {
    (0..3)
        .map(|axis| (i64::from(from[axis]) - i64::from(to[axis])).abs())
        .max()
        .unwrap_or(0)
        <= range
}

pub fn linked(game: &Game, own: i32, at: [i32; 3], range: i64) -> i64 {
    let now = game.game_time();
    let Ok(seen) = SEEN.lock() else {
        return 0;
    };
    let count = seen
        .iter()
        .filter(|(id, s)| {
            **id != own
                && now - s.tick < WINDOW
                && s.level == game.level
                && game.is_loaded(s.pos)
                && reach(at, s.pos, range)
        })
        .count();
    i64::try_from(count).unwrap_or(0)
}

pub fn power(game: &mut Game, from: [i32; 3], id: i32) -> Option<(u64, u64)> {
    let pos = capacitor_at(game, id)?;
    game.native_with_mod_block_entity(pos, |other| {
        reach(from, pos, int(&other.nbt, RANGE)).then(|| {
            (
                to_u64(int(&other.nbt, STORED)),
                to_u64(int(&other.nbt, CAPACITY)),
            )
        })
    })?
}

pub fn take(game: &mut Game, from: [i32; 3], id: i32, amount: u64) -> u64 {
    let Some(pos) = capacitor_at(game, id) else {
        return 0;
    };
    game.native_with_mod_block_entity(pos, |other| {
        if !reach(from, pos, int(&other.nbt, RANGE)) {
            return 0;
        }
        let stored = to_u64(int(&other.nbt, STORED));
        let moved = amount.min(stored);
        machine::put(&mut other.nbt, STORED, &to_i64(stored - moved));
        moved
    })
    .unwrap_or(0)
}

pub fn give(game: &mut Game, from: [i32; 3], id: i32, amount: u64) -> u64 {
    let Some(pos) = capacitor_at(game, id) else {
        return 0;
    };
    game.native_with_mod_block_entity(pos, |other| {
        if !reach(from, pos, int(&other.nbt, RANGE)) {
            return 0;
        }
        let stored = to_u64(int(&other.nbt, STORED));
        let capacity = to_u64(int(&other.nbt, CAPACITY));
        let moved = amount.min(capacity.saturating_sub(stored));
        machine::put(&mut other.nbt, STORED, &to_i64(stored + moved));
        moved
    })
    .unwrap_or(0)
}

pub fn card_target(stack: &Stack) -> Option<i32> {
    bridge::custom_data_text(stack.extra.as_deref())
        .get(CARD)?
        .parse::<i32>()
        .ok()
        .filter(|id| *id != 0)
}

pub fn write_card(stack: &mut Stack, id: i32) -> bool {
    let mut components = stack
        .extra
        .as_deref()
        .and_then(component_text::read)
        .unwrap_or_default();
    let mut data = match components.get(&"minecraft:custom_data".into()) {
        Some(Tag::Compound(data)) => data.clone(),
        _ => Compound::default(),
    };
    data.insert(CARD.into(), Tag::String(id.to_string().as_str().into()));
    components.insert("minecraft:custom_data".into(), Tag::Compound(data));
    match component_text::write(&components) {
        Some(text) => {
            stack.extra = Some(text);
            true
        }
        None => false,
    }
}
