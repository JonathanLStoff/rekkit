//! Applied Energistics in the game: blocks and items on one side, the rules of the `ae` crate on the other.

pub mod blocks;
pub mod clicks;
pub mod craft;
pub mod devices;
pub mod grind;
pub mod layout;
pub mod looks;
pub mod net;
pub mod pages;
pub mod power;
pub mod stores;
pub mod windows;

use ae::item::{Item, Stack};
use ae::network::Pos;
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

pub const NS: &str = "applied_energistics";
/// In the order of `ae::network::SIDES`.
pub const SIDES: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];
pub const NAMES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];

/// What the ore dictionary calls an item, asked once.
static ORES: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    blocks::register(r);
    clicks::register(r);
    pages::register(r);
}

pub fn id(name: &str) -> String {
    format!("{NS}:{name}")
}

/// The name of one of our blocks or items.
pub fn name_of(id: &str) -> Option<&str> {
    id.strip_prefix(NS)?.strip_prefix(':')
}

pub fn stack_of(stack: &rekkit_hooks::Stack) -> Stack {
    let item = Item {
        id: stack.item.clone(),
        damage: i32::try_from(stack.damage).unwrap_or(0),
        extra: stack.extra.clone(),
    };
    item.many(i64::from(stack.count))
}

pub fn item_of(item: &Item, count: i64) -> rekkit_hooks::Stack {
    rekkit_hooks::Stack {
        item: item.id.clone(),
        count: u32::try_from(count).unwrap_or(0),
        damage: u32::try_from(item.damage).unwrap_or(0),
        extra: item.extra.clone(),
    }
}

pub fn max_stack(game: &Game, id: &str) -> u32 {
    let key = game.key(id);
    key.and_then(|key| game.host.max_stack_size(key))
        .unwrap_or(64)
}

/// Two items with the same name here count as the same for filters and recipes.
pub fn ore(game: &Game, id: &str) -> Option<String> {
    let mut known = ORES.lock().unwrap_or_else(PoisonError::into_inner);
    let known = known.get_or_insert_default();
    if let Some(ore) = known.get(id) {
        return ore.clone();
    }
    let tags = game.host.tags();
    let names = tags.item_tags(game.key(id)?)?;
    let names = names.into_iter().filter_map(|tag| tags.name(tag));
    let ore = stores::ore_name(names.map(|name| name.to_string()));
    known.insert(id.into(), ore.clone());
    ore
}

/// The side the block at `pos` faces.
pub fn side_at(game: &Game, pos: Pos) -> Option<usize> {
    let facing = game.native_block_property(pos, "facing")?;
    NAMES.iter().position(|name| *name == facing)
}

/// Sets a property that is not so yet; false when it was.
pub fn set_property(game: &mut Game, pos: Pos, key: &str, value: &str) -> bool {
    let now = game.native_block_property(pos, key);
    now.is_some_and(|now| now != value) && game.native_set_block_property(pos, key, value)
}
