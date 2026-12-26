//! The project table: keeps its result slot in step with its grid.

use super::bridge;
use crate::{Entity, Game};
use mod_api::{Identifier, RecipeInput};
use rp2::machine::project_table::{self, Crafting, Plan};

fn lookup(game: &Game, grid: &[Option<rp2::ItemStack>; 9]) -> Crafting {
    let engine = |s: &rp2::ItemStack| game.engine(&bridge::engine_stack(s));
    let slots: Vec<_> = grid.iter().map(|s| s.as_ref().and_then(engine)).collect();
    if slots.iter().all(Option::is_none) {
        return Crafting::default();
    }
    let Ok(kind) = Identifier::parse("minecraft:crafting") else {
        return Crafting::default();
    };
    let input = RecipeInput::Crafting {
        width: 3,
        height: 3,
        slots,
    };
    let Ok(Some(made)) = game.level.recipe_for(&*game.host, &kind, &input) else {
        return Crafting::default();
    };
    let domain = |s: &mod_api::ItemStack| bridge::stack(&game.stack(s));
    Crafting {
        result: Some(domain(&made.output)),
        rest: std::array::from_fn(|i| made.remainders.get(i)?.as_ref().map(domain)),
    }
}

/// What the plan item in the table's slot says.
pub fn plan_of(items: &[Option<rp2::ItemStack>]) -> Option<Plan> {
    let item = items.get(project_table::PLAN_SLOT)?.as_ref()?;
    Plan::decode(bridge::custom_data_text(item.extra.as_deref()).get("plan")?)
}

/// Runs the table once; see `project_table::step`.
fn run(game: &mut Game, pos: [i32; 3], e: &mut rp2::ModBlockEntity, open: bool) {
    let plan = plan_of(&e.items);
    let out = project_table::step(e, open, plan, |grid| lookup(game, grid));
    if let (Some(plan), Some(item)) = (out.wrote, &mut e.items[project_table::PLAN_SLOT]) {
        let entries = [("plan".to_string(), plan.encode())].into();
        if let Some(mut stack) = game.engine(&bridge::engine_stack(item)) {
            bridge::set_custom_data(&mut stack, &entries, None);
            *item = bridge::stack(&game.stack(&stack));
        }
    }
    for item in &out.spill {
        game.pop_resource(pos, bridge::engine_stack(item));
    }
}

/// True while someone has the table open.
const OPEN: &str = "open";

pub fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(game, entity);
    let mut after = before.clone();
    let open = after.nbt.contains_key(OPEN);
    run(game, pos, &mut after, open);
    bridge::store(game, &before, &after, entity);
}

/// The number of players with the table at `pos` open changed, or it is about to break.
pub fn viewers(game: &mut Game, pos: [i32; 3], viewers: u32) {
    if game.native_block(pos) != project_table::BLOCK_ID {
        return;
    }
    let Some(before) = bridge::copy(game, pos) else {
        return;
    };
    let mut after = before.clone();
    if viewers > 0 {
        after.nbt.insert(OPEN.into(), "1".into());
    } else {
        after.nbt.remove(OPEN);
    }
    run(game, pos, &mut after, viewers > 0);
    bridge::save(game, pos, &before, &after);
}

/// A shift-click on the result, by the acting player.
pub fn craft_many(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(game, entity);
    let mut after = before.clone();
    let plan = plan_of(&after.items);
    // The recipes are read while the player is given things.
    let shared = std::cell::RefCell::new(&mut *game);
    let spill = project_table::craft_many(
        &mut after,
        plan.as_ref(),
        |grid| lookup(&shared.borrow(), grid),
        |item| shared.borrow_mut().give_whole(&bridge::engine_stack(item)),
    );
    for item in &spill {
        game.pop_resource(pos, bridge::engine_stack(item));
    }
    bridge::store(game, &before, &after, entity);
}
