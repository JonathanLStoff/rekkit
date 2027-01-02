use super::{
    BINDER_BUTTONS, BUILD, LIST_ORIGIN, LIST_ROWS, LIST_STEP, PAGES, SCROLL_DOWN, SCROLL_UP,
    TAKE_BASE, TITLE, id_of, page_with, rect, resized, set_pages, set_view, stack_of, symbol_id,
    symbol_index, symbol_of,
};
use ex::block_entities::page_binder::{self, AGE_BOOK, COVER, COVER_ITEMS, INPUT, OUTPUT};
use ex::block_entities::writing_desk::PAGE;
use mod_api::{Compound, ItemStack};
use rekkit_hooks::Entity;
use rekkit_hooks::bridge;
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};

const HOLD: &str = "mystcraft:hold";
const VIEW_KEY: &str = "mystcraft_view";
const TAKE_LAST: i32 = TAKE_BASE + 899;

fn list(nbt: &Compound) -> Vec<String> {
    machine::get::<Vec<String>>(nbt, PAGES).unwrap_or_default()
}

fn view(nbt: &Compound) -> usize {
    machine::get::<i32>(nbt, VIEW_KEY).unwrap_or(0).max(0) as usize
}

fn bottom(count: usize) -> usize {
    count.saturating_sub(LIST_ROWS)
}

pub(super) fn data(entity: &Entity) -> Vec<i32> {
    let pages = list(&entity.nbt);
    let title = machine::get::<String>(&entity.nbt, TITLE).unwrap_or_default();
    let cover = entity.items.get(COVER).is_some_and(Option::is_some);
    let open = entity.items.get(OUTPUT).is_some_and(Option::is_none);
    let bindable = page_binder::check(pages.len(), &title).is_ok() && cover && open;
    let shown = view(&entity.nbt).min(bottom(pages.len()));
    let mut out = vec![i32::from(bindable), pages.len() as i32, shown as i32];
    out.extend(pages.iter().map(|id| symbol_index(id)));
    out
}

pub(super) fn draw(page: &mut Page, values: &[i64]) {
    let count = values.get(1).copied().unwrap_or(0) as usize;
    let shown = values.get(2).copied().unwrap_or(0) as usize;
    set_view(shown as i32);
    let [(_, bind, bind_size), (_, up, up_size), (_, down, down_size)] = BINDER_BUTTONS;
    if values.first().copied().unwrap_or(0) == 1 {
        page.button(rect(bind, bind_size), "Bind");
    }
    page.button(rect(up, up_size), "^");
    page.button(rect(down, down_size), "v");
    page.text(&format!("pages: {count}"), [30.0, 20.0], LABEL);
    for row in 0..LIST_ROWS {
        let Some(&index) = values.get(3 + shown + row) else {
            break;
        };
        let name = symbol_id(index as i32).unwrap_or("?");
        let at = [LIST_ORIGIN[0], LIST_ORIGIN[1] + row as f32 * LIST_STEP];
        page.text(&format!("{}. {name}", shown + row + 1), at, LABEL);
    }
}

pub(super) fn tick(entity: &mut Entity) {
    let Some(input) = entity.items.get(INPUT).cloned().flatten() else {
        machine::put(&mut entity.nbt, HOLD, &false);
        return;
    };
    if machine::get::<bool>(&entity.nbt, HOLD).unwrap_or(false) {
        return;
    }
    let _ = absorb(entity, &input);
}

fn absorb(entity: &mut Entity, input: &ItemStack) -> Option<()> {
    if id_of(input.item()) != Some(PAGE) {
        return None;
    }
    let symbol = symbol_of(input)?;
    let rest = (input.count() > 1)
        .then(|| resized(input, input.count() - 1))
        .flatten();
    let mut pages = list(&entity.nbt);
    pages.push(symbol);
    *entity.items.get_mut(INPUT)? = rest;
    machine::put(&mut entity.nbt, PAGES, &pages);
    Some(())
}

pub(super) fn menu(entity: &mut Entity, button: i32) {
    match button {
        BUILD => {
            let _ = build(entity);
        }
        SCROLL_UP | SCROLL_DOWN => scroll(entity, button),
        TAKE_BASE..=TAKE_LAST => {
            let _ = take_out(entity, (button - TAKE_BASE) as usize);
        }
        _ => {}
    }
}

fn scroll(entity: &mut Entity, button: i32) {
    let step = if button == SCROLL_UP {
        -(LIST_ROWS as i64)
    } else {
        LIST_ROWS as i64
    };
    let last = bottom(list(&entity.nbt).len()) as i64;
    let at = (view(&entity.nbt) as i64 + step).clamp(0, last);
    machine::put(&mut entity.nbt, VIEW_KEY, &(at as i32));
}

fn take_out(entity: &mut Entity, index: usize) -> Option<()> {
    if entity.items.get(INPUT)?.is_some() {
        return None;
    }
    let mut pages = list(&entity.nbt);
    if index >= pages.len() {
        return None;
    }
    let symbol = pages.remove(index);
    *entity.items.get_mut(INPUT)? = Some(page_with(&symbol)?);
    machine::put(&mut entity.nbt, PAGES, &pages);
    machine::put(&mut entity.nbt, HOLD, &true);
    Some(())
}

fn build(entity: &mut Entity) -> Option<()> {
    let pages = list(&entity.nbt);
    let title = machine::get::<String>(&entity.nbt, TITLE).unwrap_or_default();
    page_binder::check(pages.len(), &title).ok()?;
    if entity.items.get(OUTPUT)?.is_some() {
        return None;
    }
    let cover = entity.items.get(COVER)?.clone()?;
    if !COVER_ITEMS.contains(&id_of(cover.item())?) {
        return None;
    }
    let rest = (cover.count() > 1)
        .then(|| resized(&cover, cover.count() - 1))
        .flatten();
    let mut book = stack_of(AGE_BOOK, 1)?;
    set_pages(&mut book, &pages)?;
    let data = bridge::custom_data(&book);
    bridge::set_custom_data(&mut book, &data, Some(&title));
    *entity.items.get_mut(OUTPUT)? = Some(book);
    *entity.items.get_mut(COVER)? = rest;
    machine::put(&mut entity.nbt, PAGES, &Vec::<String>::new());
    machine::put(&mut entity.nbt, TITLE, &String::new());
    machine::put(&mut entity.nbt, VIEW_KEY, &0i32);
    Some(())
}
