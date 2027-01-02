//! The quartz grind stone, and the crank on top of it.

use super::stores::{set_slot, slots};
use super::{id, item_of, set_property, side_at};
use ae::grinder::{TURN, recipe};
use ae::item::{Item, Stack};
use ae::network::{Pos, beside};
use mod_api::*;
use rekkit_hooks::{Game, machine};

/// The slot of what is being ground.
const INSIDE: usize = 6;
const TURNED: &str = "turned";
const LEFT: &str = "left";

/// Puts a crank on the stone; false when there is no room.
pub fn set_crank(game: &mut Game, stone: Pos) -> bool {
    let above = beside(stone, 1);
    game.native_block(above) == "minecraft:air" && game.set_block(above, &id("crank_top"))
}

/// A click on the crank at `pos`: it turns once, and the stone takes something in.
pub fn turn(game: &mut Game, pos: Pos) {
    let starts = game.native_with_mod_block_entity(pos, |e| {
        let left = machine::get::<u8>(&e.nbt, LEFT).unwrap_or(0);
        if left == 0 {
            machine::put(&mut e.nbt, LEFT, &TURN);
        }
        left == 0
    });
    if starts == Some(true) {
        take_in(game, beside(pos, 0));
    }
}

fn take_in(game: &mut Game, stone: Pos) {
    let held = slots(game, stone);
    if held.get(INSIDE).is_none_or(Option::is_some) {
        return;
    }
    for (slot, stack) in held.iter().take(3).enumerate() {
        let Some(stack) = stack else { continue };
        let Some(recipe) = recipe(&stack.item.id).filter(|r| r.needs <= stack.count) else {
            continue;
        };
        let left = stack.item.many(stack.count - recipe.needs);
        set_slot(
            game,
            stone,
            slot as u32,
            Some(&left).filter(|s| s.count > 0),
        );
        let taken = stack.item.many(recipe.needs);
        set_slot(game, stone, INSIDE as u32, Some(&taken));
        return;
    }
}

/// The crank's tick. Without a stone below it falls off.
pub fn tick(game: &mut Game, pos: Pos, nbt: &mut Compound) {
    let stone = beside(pos, 0);
    if game.native_block(stone) != id("quartz_grindstone") {
        game.set_block(pos, "minecraft:air");
        game.pop_resource(pos, item_of(&Item::plain(&id("wooden_crank")), 1));
        return;
    }
    let left = machine::get::<u8>(nbt, LEFT).unwrap_or(0);
    if left == 0 {
        return;
    }
    machine::put(nbt, LEFT, &(left - 1));
    let step = (TURN - left + 1) * 8 / TURN % 8;
    set_property(game, pos, "turn", &step.to_string());
    if left == 1 {
        grind(game, stone);
    }
}

/// The stone turned once (`applyForce`).
fn grind(game: &mut Game, stone: Pos) {
    let held = slots(game, stone);
    let Some(inside) = held.get(INSIDE).cloned().flatten() else {
        return;
    };
    let Some(recipe) = recipe(&inside.item.id) else {
        return;
    };
    let turned = game.native_with_mod_block_entity(stone, |e| {
        let turned = machine::get::<u32>(&e.nbt, TURNED).unwrap_or(0) + 1;
        let done = turned >= recipe.turns;
        machine::put(&mut e.nbt, TURNED, &if done { 0 } else { turned });
        done
    });
    if turned != Some(true) {
        return;
    }
    set_slot(game, stone, INSIDE as u32, None);
    let made = Item::plain(recipe.output);
    let mut left = recipe.gives;
    let most = i64::from(super::max_stack(game, &made.id));
    for same in [true, false] {
        for slot in 3..INSIDE {
            let has = match held.get(slot).cloned().flatten() {
                Some(Stack { item, count }) if same && item == made => count,
                None if !same => 0,
                _ => continue,
            };
            let went = left.min(most - has);
            if went > 0 && set_slot(game, stone, slot as u32, Some(&made.many(has + went))) {
                left -= went;
            }
        }
    }
    if left > 0 {
        let front = side_at(game, stone).unwrap_or(2);
        game.pop_resource(beside(stone, front), item_of(&made, left));
    }
}
