//! The texts on the arcane worktable's screen, and the result its wand cannot pay for (`tc::arcane_worktable_screen`).
//! The client works them out from the slots it sees, its own research and the recipes the server sent.

use mod_api::*;
use rekkit_hooks::{bridge, game};
use tc::arcane_worktable::{GRID, WAND};
use tc::arcane_worktable_screen::{RESULT_AT, SCALE, overlay};
use tc::aspects::table::Facts;
use tc::items::wand_vis::CastingWand;
use tc::recipes::book::grid_item;
use tc::recipes::grid::CraftGrid;

use crate::glue::aspect_table::GameFacts;
use crate::glue::items::casting_wand;
use crate::glue::{recipe_types, research};

/// Nothing of its own: the block's part draws the panel and then calls [`draw`].
pub fn register(_r: &mut dyn Registrar) {}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    let slot = |slot| menu.slot(host, slot).flatten();
    let Some(wand) = slot(WAND) else {
        return;
    };
    let Some(kind) = CastingWand::from_id(&wand.item().id(host)) else {
        return;
    };
    let recipe = arcane(host, GRID.map(slot));
    let charge = casting_wand::vis(&wand).unwrap_or(0);
    let shown = overlay(kind, charge, recipe.as_ref().map(|(_, cost)| *cost));

    let [x, y] = event.origin;
    if shown.result
        && let Some((Some(result), _)) = &recipe
    {
        let at = [x + RESULT_AT[0], y + RESULT_AT[1]];
        event.draw.gui_draw_item_with(result, at, None);
    }
    for line in &shown.lines {
        let [left, top] = line.at(event.draw.text_width(&line.text));
        let at = [x + left, y + top];
        event
            .draw
            .text_scaled(&line.text, at, line.color, line.shadow, SCALE);
    }
}

/// The arcane recipe in the grid that this player knows: its result, and the price for them.
fn arcane(
    host: &dyn ClientHost,
    grid: impl Iterator<Item = Option<ItemStack>>,
) -> Option<(Option<ItemStack>, i32)> {
    let mut craft = CraftGrid::default();
    for (cell, stack) in craft.cells.iter_mut().zip(grid) {
        *cell = stack.map(|stack| grid_item(&bridge::stack(&game::seen(host, &stack))));
    }
    if craft.cells.iter().all(Option::is_none) {
        return None;
    }
    let (list, known) = (research::list(host), research::client_known());
    let facts = GameFacts(host);
    let book = recipe_types::client_book(host);
    let recipe = book.find_arcane(
        &craft,
        |key| known.is_complete(&list, key),
        |item, tag| facts.in_tag(item, tag),
    )?;
    let vis = i32::try_from(recipe.vis).unwrap_or(i32::MAX);
    let cost = casting_wand::cost(host, host.local_player()?, vis);
    let output = bridge::engine_stack(&recipe.output);
    let item = Identifier::parse(&output.item).ok();
    let item = item.and_then(|id| host.item_key(&id));
    Some((item.and_then(|item| game::build(item, &output)), cost))
}
