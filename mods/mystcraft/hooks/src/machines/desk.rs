use super::{
    CELL_COLS, CELL_COUNT, CELL_ORIGIN, CELL_STEP, SCROLL_DOWN, SCROLL_STEP, SCROLL_UP,
    SYMBOL_DOWN, SYMBOL_STEP, SYMBOL_UP, WRITE_BASE, id_of, ink_of, page_with, resized, set_ink,
    set_view, stack_of, symbol_id, symbol_index, symbol_of,
};
use crate::items::linking;
use crate::page_art;
use ex::block_entities::page_binder::AGE_BOOK;
use ex::block_entities::writing_desk::{
    self, EMPTY_SLOT, GLASS_BOTTLE, INK_CAPACITY, INK_SLOT, INPUT_SLOT, NOTEBOOK, NOTEBOOK_COUNT,
    PAGE, PAPER, PAPER_SLOT, TAB_SLOTS, VIAL,
};
use mod_api::{Compound, DrawContext, ItemStack};
use rekkit_hooks::Entity;
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};

const FIRST_NOTEBOOK: &str = "mystcraft:first_notebook";
const SYMBOL_AT: &str = "mystcraft:symbol_at";
const GAUGE_AT: [f32; 2] = [62.0, 114.0];
const GAUGE_WIDTH: f32 = 100.0;
const GAUGE_HEIGHT: f32 = 6.0;
const GAUGE_FILL: u32 = 0xFF2A_6FDB;

fn active(items: &[Option<ItemStack>]) -> Option<usize> {
    TAB_SLOTS.clone().find(|&at| {
        items
            .get(at)
            .and_then(Option::as_ref)
            .is_some_and(|stack| matches!(id_of(stack.item()), Some(NOTEBOOK | AGE_BOOK)))
    })
}

fn list_at(items: &[Option<ItemStack>], tab: usize) -> Option<Vec<String>> {
    items.get(tab)?.as_ref().map(linking::read_pages)
}

fn symbol_at(nbt: &Compound) -> usize {
    machine::get::<i64>(nbt, SYMBOL_AT).unwrap_or(0).max(0) as usize
}

pub(super) fn data(entity: &Entity) -> Vec<i32> {
    let list = active(&entity.items)
        .and_then(|tab| list_at(&entity.items, tab))
        .unwrap_or_default();
    let at = symbol_at(&entity.nbt);
    let first = machine::get::<i64>(&entity.nbt, FIRST_NOTEBOOK).unwrap_or(0);
    let mut out = vec![
        ink_of(&entity.nbt) as i32,
        first as i32,
        list.len() as i32,
        at as i32,
    ];
    for i in 0..CELL_COUNT {
        out.push(list.get(at + i).map_or(0, |id| symbol_index(id)));
    }
    out
}

pub(super) fn draw_cells(event: &mut dyn DrawContext, values: &[i64]) {
    let at = |i: usize| values.get(i).copied().unwrap_or(0);
    set_view(at(3) as i32);
    for i in 0..CELL_COUNT {
        let Some(id) = symbol_id(at(4 + i) as i32) else {
            continue;
        };
        let origin = [
            CELL_ORIGIN[0] + (i % CELL_COLS) as f32 * CELL_STEP,
            CELL_ORIGIN[1] + (i / CELL_COLS) as f32 * CELL_STEP,
        ];
        page_art::draw(event, origin, id);
    }
}

pub(super) fn draw(page: &mut Page, values: &[i64]) {
    let capacity = i64::from(INK_CAPACITY);
    let ink = values.first().copied().unwrap_or(0).clamp(0, capacity);
    page.text(&format!("ink: {ink} mB"), [62.0, 100.0], LABEL);
    let filled = GAUGE_WIDTH * ink as f32 / capacity as f32;
    page.fill([GAUGE_AT[0], GAUGE_AT[1], filled, GAUGE_HEIGHT], GAUGE_FILL);
    page.text("scroll notebooks", [62.0, 124.0], LABEL);
}

pub(super) fn tick(entity: &mut Entity) {
    pour(entity);
}

fn pour(entity: &mut Entity) -> Option<()> {
    let vial = entity.items.get(INK_SLOT)?.clone()?;
    if id_of(vial.item()) != Some(VIAL) {
        return None;
    }
    let next = writing_desk::pour(ink_of(&entity.nbt))?;
    let bottles = match entity.items.get(EMPTY_SLOT)?.clone() {
        None => 1,
        Some(bottle) => {
            if id_of(bottle.item()) != Some(GLASS_BOTTLE) || bottle.count() >= 64 {
                return None;
            }
            bottle.count() + 1
        }
    };
    let bottle = stack_of(GLASS_BOTTLE, bottles)?;
    let vial_left = vial.count() - 1;
    let vial_rest = if vial_left > 0 {
        Some(resized(&vial, vial_left)?)
    } else {
        None
    };
    *entity.items.get_mut(EMPTY_SLOT)? = Some(bottle);
    *entity.items.get_mut(INK_SLOT)? = vial_rest;
    set_ink(&mut entity.nbt, next);
    Some(())
}

pub(super) fn menu(entity: &mut Entity, button: i32) {
    match button {
        SCROLL_UP | SCROLL_DOWN => {
            let at = machine::get::<i64>(&entity.nbt, FIRST_NOTEBOOK).unwrap_or(0);
            let step = (if button == SCROLL_UP { -1 } else { 1 }) * SCROLL_STEP as i64;
            let max = NOTEBOOK_COUNT.saturating_sub(SCROLL_STEP) as i64;
            machine::put(&mut entity.nbt, FIRST_NOTEBOOK, &(at + step).clamp(0, max));
        }
        SYMBOL_UP | SYMBOL_DOWN => {
            let total = active(&entity.items)
                .and_then(|tab| list_at(&entity.items, tab))
                .map_or(0, |list| list.len());
            let step = (if button == SYMBOL_UP { -1 } else { 1 }) * SYMBOL_STEP as i64;
            let max = total.saturating_sub(1) as i64;
            let next = (symbol_at(&entity.nbt) as i64 + step).clamp(0, max);
            machine::put(&mut entity.nbt, SYMBOL_AT, &next);
        }
        WRITE_BASE..=999 => {
            let _ = write(entity, (button - WRITE_BASE) as usize);
        }
        _ => {}
    }
}

fn write(entity: &mut Entity, index: usize) -> Option<()> {
    let tab = active(&entity.items)?;
    let symbol = list_at(&entity.items, tab)?.get(index)?.clone();
    ex::symbols::find(&symbol)?;
    let left = writing_desk::pay(ink_of(&entity.nbt))?;
    let updates = plan(&entity.items, &symbol)?;
    for (at, stack) in updates {
        *entity.items.get_mut(at)? = stack;
    }
    set_ink(&mut entity.nbt, left);
    Some(())
}

fn plan(items: &[Option<ItemStack>], symbol: &str) -> Option<Vec<(usize, Option<ItemStack>)>> {
    match items.get(INPUT_SLOT)?.as_ref() {
        None => {
            let paper = items
                .get(PAPER_SLOT)?
                .as_ref()
                .filter(|paper| id_of(paper.item()) == Some(PAPER))?;
            let rest = (paper.count() > 1)
                .then(|| resized(paper, paper.count() - 1))
                .flatten();
            Some(vec![
                (INPUT_SLOT, Some(page_with(symbol)?)),
                (PAPER_SLOT, rest),
            ])
        }
        Some(blank) if id_of(blank.item()) == Some(PAGE) && symbol_of(blank).is_none() => {
            if blank.count() == 1 {
                Some(vec![(INPUT_SLOT, Some(page_with(symbol)?))])
            } else if items.get(EMPTY_SLOT)?.is_none() {
                Some(vec![
                    (INPUT_SLOT, resized(blank, blank.count() - 1)),
                    (EMPTY_SLOT, Some(page_with(symbol)?)),
                ])
            } else {
                None
            }
        }
        Some(book) => {
            let kind = id_of(book.item())?;
            let open = match kind {
                NOTEBOOK => true,
                AGE_BOOK => linking::read_link(book).is_none() && linking::read_age(book).is_none(),
                _ => false,
            };
            if !open {
                return None;
            }
            let mut pages = linking::read_pages(book);
            pages.push(symbol.to_owned());
            let mut updated = book.clone();
            super::set_pages(&mut updated, &pages)?;
            Some(vec![(INPUT_SLOT, Some(updated))])
        }
    }
}
