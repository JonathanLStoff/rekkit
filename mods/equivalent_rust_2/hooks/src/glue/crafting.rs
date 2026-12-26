//! Crafting the mod adds on top of the recipes: the covalence repair (no recipe matches it), and the
//! Klein stars, a star made from stars taking their points. The philosopher's stone stays in the grid
//! through its content (`crafting_remainder`), not here.

use super::kit;
use ee2::klein::Star;
use ee2::repair;
use mod_api::*;
use rekkit_hooks::Game;

/// `prepare_item_craft_result`: a covalence repair where no recipe matched, else a Klein star made from
/// other stars gets the points of those stars.
pub fn result(host: &mut dyn ServerHost, event: &mut PrepareItemCraftResultEvent<'_>) {
    let Some(game) = Game::new(host) else {
        return;
    };
    if event.result.is_none() {
        *event.result = repaired(&game, event.inputs);
        return;
    }
    let Some(result) = event.result.as_mut() else {
        return;
    };
    merge_points(&game, event.inputs, result);
}

/// `prepare_block_craft` in a crafter: the crafter has no craft-result event, so its grid is read here.
pub fn block_result(host: &mut dyn ServerHost, event: &mut PrepareBlockCraftEvent<'_>) {
    if !event.kind.ends_with("crafter") {
        return;
    }
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let Some(result) = event.result.as_mut() else {
        return;
    };
    let grid = game.stored(event.pos);
    let star = Star::from_id(kit::seen(&game, result).id());
    if grid.iter().all(Option::is_none) && star.is_some_and(|star| star != Star::Ein) {
        // The stars that go in cannot be read: nothing is made, else their points would be lost.
        *event.result = None;
        return;
    }
    merge_points(&game, &grid, result);
}

/// A Klein star in the result gets the points of the stars in the grid.
fn merge_points(game: &Game, inputs: &[Option<ItemStack>], result: &mut ItemStack) {
    let mut item = kit::seen(game, result);
    if Star::from_id(item.id()).is_none() {
        return;
    }
    let points = repair::merged_points(
        inputs
            .iter()
            .flatten()
            .map(|input| kit::seen(game, input).points),
    );
    if points == 0 {
        return;
    }
    item.points = points;
    if let Some(made) = kit::made(game, &item) {
        *result = made;
    }
}

/// `AddRepairRecipe`: one damaged item and exactly its covalence dust, nothing else, makes the item whole.
fn repaired(game: &Game, inputs: &[Option<ItemStack>]) -> Option<ItemStack> {
    let cells: Vec<&ItemStack> = inputs.iter().flatten().collect();
    let mut repairs = cells.iter().filter_map(|cell| {
        let id = game.item_id(cell.item());
        repair::repair(&id).map(|found| (*cell, found))
    });
    let (damaged, (dust, count)) = repairs.next()?;
    if repairs.next().is_some() {
        return None;
    }
    let dusts = cells
        .iter()
        .filter(|cell| game.item_id(cell.item()) == dust)
        .count();
    let count = usize::try_from(count).ok()?;
    if cells.len() != count + 1 || dusts != count {
        return None;
    }
    let mut whole = kit::seen(game, damaged);
    whole.stack.damage = 0;
    kit::made(game, &whole)
}
