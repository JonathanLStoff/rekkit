//! A price with several ways to pay it, as the original's `Consume...` chains: the first way the
//! player can pay whole is taken, and nothing else is touched.

use super::kit;
use rekkit_hooks::Game;

/// The main inventory's slots.
const SLOTS: usize = 36;

/// One way to pay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coin {
    /// Points from one Klein star.
    Klein(i32),
    /// This many of an item, from any slots.
    Items(&'static str, u32),
}

/// Pays with the first of `ways` the player can; false, with nothing taken, when there is none.
pub fn pay(game: &mut Game, ways: &[Coin]) -> bool {
    ways.iter().any(|&way| match way {
        Coin::Klein(points) => drain(game, points),
        Coin::Items(id, count) => take(game, id, count),
    })
}

fn drain(game: &mut Game, points: i32) -> bool {
    for slot in 0..SLOTS {
        let Some(stack) = game.slot(slot).and_then(|stack| game.engine(&stack)) else {
            continue;
        };
        let mut star = kit::seen(game, &stack);
        if star.star().is_none() || !star.drain(points) {
            continue;
        }
        let Some(left) = kit::made(game, &star) else {
            continue;
        };
        let left = game.stack(&left);
        game.set_slot(slot, Some(&left));
        return true;
    }
    false
}

fn take(game: &mut Game, id: &str, count: u32) -> bool {
    let mut owed = count;
    let mut found = Vec::new();
    for slot in 0..SLOTS {
        if owed == 0 {
            break;
        }
        let Some(stack) = game.slot(slot).filter(|stack| stack.item == id) else {
            continue;
        };
        let part = stack.count.min(owed);
        owed -= part;
        found.push((slot, stack, part));
    }
    if owed > 0 {
        return false;
    }
    for (slot, mut stack, part) in found {
        stack.count -= part;
        game.set_slot(slot, (stack.count > 0).then_some(&stack));
    }
    true
}
