//! The mod's hooks, one file for each kind of block.

mod alyzers;
pub mod bags;
mod bees;
mod bees_alveary;
mod bees_analyzer;
pub mod bees_book;
pub mod bees_candle;
pub mod bees_carts;
mod bees_escritoire;
mod bees_hives;
pub mod bees_items;
pub mod bees_tools;
mod bees_world;
pub mod butterflies;
mod circuits;
mod engines;
mod farms;
pub mod items;
mod machines;
pub mod mail;
mod old_farms;
mod power;
mod screens;
mod soils;
pub mod soldering;
pub mod trees;
pub mod trees_chests;
pub mod villagers;
mod worktable;

use mod_api::{Registrar, ServerHost};
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::util::XorShift64;
use rekkit_hooks::{Game, Stack};

pub fn register(r: &mut dyn Registrar) {
    machines::register(r);
    engines::register(r);
    items::register(r);
    bees::register(r);
    bees_alveary::register(r);
    bees_candle::register(r);
    bees_carts::register(r);
    bees_analyzer::register(r);
    bees_book::register(r);
    bees_escritoire::register(r);
    bees_hives::register(r);
    bees_items::register(r);
    bees_tools::register(r);
    bags::register(r);
    circuits::register(r);
    farms::register(r);
    mail::register(r);
    old_farms::register(r);
    soils::register(r);
    soldering::register(r);
    worktable::register(r);
    trees::register(r);
    trees_chests::register(r);
    butterflies::register(r);
}

/// The front of the block faces the placer.
fn facing_toward(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

fn stack_size(host: &dyn ServerHost, game_key: Option<mod_api::ItemKey>) -> u32 {
    game_key
        .and_then(|key| host.max_stack_size(key))
        .unwrap_or(64)
}

/// A container slot's stack as the rules know it.
fn held(game: &Game, stack: &mod_api::ItemStack) -> Held {
    let stack = game.stack(stack);
    Held {
        max_stack_size: stack_size(game.host, game.key(&stack.item)),
        item_id: stack.item,
        count: stack.count,
        damage: stack.damage as u16,
        extra: stack.extra,
    }
}

/// The engine's stack for a rules' stack, if there is such an item.
fn engine_stack(game: &Game, held: &Held) -> Option<mod_api::ItemStack> {
    game.engine(&loose(held))
}

/// A rules' stack as the game's helpers take it.
fn loose(held: &Held) -> Stack {
    Stack {
        item: held.item_id.clone(),
        count: held.count,
        damage: u32::from(held.damage),
        extra: held.extra.clone(),
    }
}

/// A die for this seed. Times and places differ in few bits and one step of the die spreads them too
/// little, so they are mixed first (splitmix64): the same block would roll the same at every tick.
fn rolls(seed: u64) -> XorShift64 {
    let mut seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    seed = (seed ^ seed >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    seed = (seed ^ seed >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
    XorShift64::new(seed ^ seed >> 31)
}
