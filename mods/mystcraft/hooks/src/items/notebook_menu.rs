use std::sync::{Mutex, PoisonError};

use super::linking;
use super::notebook;
use super::page;
use crate::book_screen::{self, COLS, ROWS};
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;

pub const PAGE: &str = "mystcraft:page";
const VIEW: usize = COLS * ROWS;

struct Open {
    uuid: u128,
    window: i32,
    scroll: usize,
    written: Vec<String>,
}

static OPEN: Mutex<Vec<Open>> = Mutex::new(Vec::new());

fn lock() -> std::sync::MutexGuard<'static, Vec<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn entry(uuid: u128, window: i32) -> Option<(usize, Vec<String>)> {
    lock()
        .iter()
        .find(|e| e.uuid == uuid && e.window == window)
        .map(|e| (e.scroll, e.written.clone()))
}

fn record(uuid: u128, window: i32, scroll: usize, written: &[String]) {
    let mut open = lock();
    if let Some(e) = open
        .iter_mut()
        .find(|e| e.uuid == uuid && e.window == window)
    {
        e.scroll = scroll;
        e.written = written.to_vec();
    }
}

fn forget(uuid: u128, window: i32) {
    lock().retain(|e| !(e.uuid == uuid && e.window == window));
}

fn held_book(game: &Game) -> Option<ItemStack> {
    let item = game.engine(&game.main_hand()?)?;
    (game.item_id(item.item()) == notebook::ID).then_some(item)
}

fn symbol_of(item: &ItemStack) -> String {
    bridge::custom_data(item)
        .remove(page::KEY)
        .unwrap_or_default()
}

fn page_stack(game: &Game, symbol: &str) -> Option<ItemStack> {
    let mut stack = ItemStack::new(game.key(PAGE)?, 1)?;
    if !symbol.is_empty() {
        let data = HashMap::from([(page::KEY.to_owned(), symbol.to_owned())]);
        bridge::set_custom_data(&mut stack, &data, None);
    }
    Some(stack)
}

fn shown(game: &Game, pages: &[String], scroll: usize) -> Option<Vec<Option<ItemStack>>> {
    let mut items = Vec::new();
    for at in book_screen::visible(scroll, pages.len()) {
        items.push(Some(page_stack(game, pages.get(at)?)?));
    }
    Some(items)
}

fn expected(pages: &[String], scroll: usize) -> Vec<Option<String>> {
    let mut view: Vec<Option<String>> = book_screen::visible(scroll, pages.len())
        .map(|at| Some(pages[at].clone()))
        .collect();
    view.resize(VIEW, None);
    view
}

fn view_of(host: &mut dyn ServerHost, uuid: u128, window: i32) -> Option<Vec<Option<String>>> {
    let slots: Vec<Option<ItemStack>> = {
        let menu = host.menu(uuid, window)?;
        (0..VIEW)
            .map(|at| menu.slot(&*host, at))
            .collect::<Option<Vec<_>>>()?
    };
    let game = Game::new(host).map(|game| game.with_player(uuid, None))?;
    slots
        .into_iter()
        .map(|slot| match slot {
            None => Some(None),
            Some(stack) if game.item_id(stack.item()) == PAGE => Some(Some(symbol_of(&stack))),
            Some(_) => None,
        })
        .collect()
}

fn commit(host: &mut dyn ServerHost, uuid: u128, window: i32) -> Option<Vec<String>> {
    let (scroll, last) = entry(uuid, window)?;
    let view = view_of(host, uuid, window)?;
    let mut game = Game::new(host).map(|game| game.with_player(uuid, None))?;
    let held = held_book(&game)?;
    let before = linking::read_pages(&held);
    if before != last {
        return None;
    }
    let range = book_screen::visible(scroll, before.len());
    let kept: Vec<String> = view.into_iter().flatten().collect();
    let pages: Vec<String> = before
        .iter()
        .take(range.start)
        .cloned()
        .chain(kept)
        .chain(before.iter().skip(range.end).cloned())
        .collect();
    let json = ::serde_json::to_string(&pages).ok()?;
    let mut item = held;
    let mut data = bridge::custom_data(&item);
    data.insert(linking::PAGES.to_owned(), json);
    bridge::set_custom_data(&mut item, &data, None);
    let whole = game.stack(&item);
    game.set_held(&whole);
    record(uuid, window, scroll, &pages);
    Some(pages)
}

fn refill(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    pages: &[String],
    scroll: usize,
) -> bool {
    let scroll = scroll.min(book_screen::max_scroll(pages.len()));
    let items = {
        let Some(game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
            return false;
        };
        shown(&game, pages, scroll)
    };
    let Some(items) = items else {
        return false;
    };
    record(uuid, window, scroll, pages);
    host.menu_set_items(uuid, window, items).is_ok()
}

fn give_loose(host: &mut dyn ServerHost, uuid: u128, window: i32, scroll: usize, last: &[String]) {
    let slots: Vec<ItemStack> = {
        let Some(menu) = host.menu(uuid, window) else {
            return;
        };
        (0..VIEW)
            .filter_map(|at| menu.slot(&*host, at))
            .flatten()
            .collect()
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let mut owed = expected(last, scroll);
    for stack in slots {
        let symbol = (game.item_id(stack.item()) == PAGE).then(|| symbol_of(&stack));
        let stored = symbol.and_then(|symbol| {
            owed.iter()
                .position(|e| e.as_deref() == Some(symbol.as_str()))
        });
        match stored {
            Some(at) => {
                owed.remove(at);
            }
            None => {
                let whole = game.stack(&stack);
                game.give(&whole);
            }
        }
    }
}

fn leave(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    if let Some((scroll, last)) = entry(uuid, window) {
        give_loose(host, uuid, window, scroll, &last);
    }
    forget(uuid, window);
    let _ = host.menu_set_items(uuid, window, vec![None; VIEW]);
    host.close_menu(uuid);
}

pub fn open(host: &mut dyn ServerHost, player: u128) -> Option<()> {
    let items = {
        let game = Game::new(host).map(|game| game.with_player(player, None))?;
        let held = held_book(&game)?;
        shown(&game, &linking::read_pages(&held), 0)?
    };
    let window = book_screen::open(host, player, book_screen::NOTEBOOK, "Notebook")?;
    let written = {
        let game = Game::new(host).map(|game| game.with_player(player, None))?;
        linking::read_pages(&held_book(&game)?)
    };
    {
        let mut open = lock();
        open.retain(|e| e.uuid != player);
        open.push(Open {
            uuid: player,
            window,
            scroll: 0,
            written,
        });
    }
    if host.menu_set_items(player, window, items).is_err() {
        leave(host, player, window);
        return None;
    }
    Some(())
}

fn sync(host: &mut dyn ServerHost, uuid: u128, window: i32) -> Option<Vec<String>> {
    let pages = commit(host, uuid, window)?;
    let (scroll, _) = entry(uuid, window)?;
    refill(host, uuid, window, &pages, scroll).then_some(pages)
}

pub fn clicked(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    if entry(uuid, window).is_none() {
        return;
    }
    if sync(host, uuid, window).is_none() {
        leave(host, uuid, window);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let open: Vec<(u128, i32)> = lock().iter().map(|e| (e.uuid, e.window)).collect();
    for (uuid, window) in open {
        let Some((scroll, last)) = entry(uuid, window) else {
            continue;
        };
        if host.menu(uuid, window).is_none() {
            forget(uuid, window);
            continue;
        }
        let Some(view) = view_of(host, uuid, window) else {
            if sync(host, uuid, window).is_none() {
                leave(host, uuid, window);
            }
            continue;
        };
        if view == expected(&last, scroll) {
            continue;
        }
        if sync(host, uuid, window).is_none() {
            leave(host, uuid, window);
        }
    }
}

pub fn scroll(host: &mut dyn ServerHost, uuid: u128, rows: isize) {
    let Some(window) = lock().iter().find(|e| e.uuid == uuid).map(|e| e.window) else {
        return;
    };
    let Some(pages) = sync(host, uuid, window) else {
        leave(host, uuid, window);
        return;
    };
    let Some((current, _)) = entry(uuid, window) else {
        return;
    };
    let max = isize::try_from(book_screen::max_scroll(pages.len())).unwrap_or(0);
    let current = isize::try_from(current).unwrap_or(0);
    let next = usize::try_from((current + rows).clamp(0, max)).unwrap_or(0);
    if !refill(host, uuid, window, &pages, next) {
        leave(host, uuid, window);
    }
}

pub fn closed(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    if entry(uuid, window).is_none() {
        return;
    }
    let _ = commit(host, uuid, window);
    forget(uuid, window);
}

pub fn slot_rules(host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
    if event.container == MenuContainer::Main {
        let item = event.stack.item().id(host).to_string();
        event.may_place &= item == PAGE;
        event.max_stack = event.max_stack.min(1);
    }
}
