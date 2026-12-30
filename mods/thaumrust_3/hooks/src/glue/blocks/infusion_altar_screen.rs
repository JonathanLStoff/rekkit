//! What lies over the infusion altar's panel (`tc::infusion_altar_screen`): the aspects its recipe needs, the texts,
//! and the result its wand cannot pay for. The client works them out from the slots it sees, its own research, the
//! recipes the server sent and the sources in the altar's block entity.

use mod_api::*;
use rekkit_hooks::{bridge, game};
use tc::arcane_worktable_screen::SCALE;
use tc::aspects::aspect::Aspect;
use tc::aspects::list::AspectList;
use tc::aspects::table::Facts;
use tc::infusion_altar::sources::Sources;
use tc::infusion_altar::{GRID, WAND};
use tc::infusion_altar_screen::{RESULT_AT, hovered, icon_at, line_at, opacity, overlay};
use tc::items::wand_vis::CastingWand;
use tc::recipes::book::grid_item;
use tc::recipes::grid::CraftGrid;
use tc::research_table_screen::aspect_lines;

use super::infusion_altar_sources as sources;
use crate::glue::aspect_table::GameFacts;
use crate::glue::client::aspect_icon::AspectIcon;
use crate::glue::items::casting_wand;
use crate::glue::{recipe_types, research};

/// Nothing of its own: the block's part draws the panel and then calls [`draw`], and [`tooltip`] for the mouse.
pub fn register(_r: &mut dyn Registrar) {}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    let slot = |slot| menu.slot(host, slot).flatten();
    let recipe = recipe(host, GRID.map(slot));
    let [x, y] = event.origin;

    if let Some(recipe) = &recipe
        && !recipe.aspects.is_empty()
    {
        let (found, ticks) = seen(host, event.pos).unwrap_or_default();
        let needs = found.needs(&recipe.aspects);
        for (n, need) in needs.iter().enumerate() {
            let icon = AspectIcon {
                amount: need.amount,
                opacity: opacity(need.found, ticks, n),
                ..AspectIcon::new(need.aspect)
            };
            let [left, top] = icon_at(n, needs.len());
            icon.draw(event.draw, [x + left, y + top]);
        }
    }

    let Some(wand) = slot(WAND) else {
        return;
    };
    let Some(kind) = CastingWand::from_id(&wand.item().id(host)) else {
        return;
    };
    let charge = casting_wand::vis(&wand).unwrap_or(0);
    let shown = overlay(kind, charge, recipe.as_ref().map(|recipe| recipe.cost));
    if shown.result
        && let Some(result) = recipe.and_then(|recipe| recipe.output)
    {
        let at = [x + RESULT_AT[0], y + RESULT_AT[1]];
        event.draw.gui_draw_item_with(&result, at, None);
    }
    for line in &shown.lines {
        let [left, top] = line_at(line, event.draw.text_width(&line.text));
        let at = [x + left, y + top];
        event
            .draw
            .text_scaled(&line.text, at, line.color, line.shadow, SCALE);
    }
}

/// Names the aspect under the mouse.
pub fn tooltip(host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    let grid = GRID.map(|slot| menu.slot(host, slot).flatten());
    let Some(recipe) = recipe(host, grid) else {
        return;
    };
    let aspects = recipe.aspects.sorted_by_name().into_iter();
    let aspects: Vec<Aspect> = aspects.map(|(aspect, _)| aspect).collect();
    if let Some(aspect) = hovered(&aspects, event.at) {
        event.lines.extend(aspect_lines(aspect));
    }
}

/// The sources the server last told of, and the time that the missing aspects pulse by.
fn seen(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<(Sources, i64)> {
    let level = host.level(host.dimension())?;
    let altar = host.block_entity(level, pos?);
    let nbt = altar.and_then(|altar| altar.data(host));
    let found = nbt.map(|nbt| sources::load(&nbt)).unwrap_or_default();
    Some((found, level.game_time(host).unwrap_or(0)))
}

/// What the grid makes for this player.
struct Shown {
    output: Option<ItemStack>,
    /// The price for them, discounts taken off.
    cost: i32,
    /// Empty for an arcane recipe.
    aspects: AspectList,
}

/// The arcane recipe in the grid that this player knows, else the infusion.
fn recipe(host: &dyn ClientHost, grid: impl Iterator<Item = Option<ItemStack>>) -> Option<Shown> {
    let mut craft = CraftGrid::default();
    for (cell, stack) in craft.cells.iter_mut().zip(grid) {
        *cell = stack.map(|stack| grid_item(&bridge::stack(&game::seen(host, &stack))));
    }
    if craft.cells.iter().all(Option::is_none) {
        return None;
    }
    let (list, known) = (research::list(host), research::client_known());
    let facts = GameFacts(host);
    let is_complete = |key: &str| known.is_complete(&list, key);
    let in_tag = |item: &str, tag: &str| facts.in_tag(item, tag);
    let book = recipe_types::client_book(host);
    let (output, vis, aspects) = match book.find_arcane(&craft, is_complete, in_tag) {
        Some(recipe) => (&recipe.output, recipe.vis, AspectList::new()),
        None => {
            let recipe = book.find_infusion(&craft, is_complete, in_tag)?;
            (&recipe.output, recipe.vis, recipe.aspects.clone())
        }
    };
    let vis = i32::try_from(vis).unwrap_or(i32::MAX);
    let cost = casting_wand::cost(host, host.local_player()?, vis);
    let output = bridge::engine_stack(output);
    let item = Identifier::parse(&output.item).ok();
    let item = item.and_then(|id| host.item_key(&id));
    Some(Shown {
        output: item.and_then(|item| game::build(item, &output)),
        cost,
        aspects,
    })
}
