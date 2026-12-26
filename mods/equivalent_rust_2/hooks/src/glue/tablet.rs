//! The transmutation tablet's screen, opened with no block from the block or from the item.
//!
//! Its stacks live only in the player's `Tablet`, kept in the player's persistent data and saved in
//! the same transaction as every change (under `PlayerPersisted`, the part a death keeps). The menu's slots are backed by nothing, so the engine moves
//! nothing: every click comes to `clicked`, which does PICKUP and QUICK_MOVE and refuses the rest.
//! The shown results are pictures, pushed with `menu_set_items`; only `take_result` gives one out.
//! Because the stacks are always in the saved data, a disconnect, death, crash or server stop needs no
//! handling of its own: they are there at the next opening.

use ee2::item::Item;
use ee2::tablet::{self, FIRST_RESULT, RESULT_COUNT, TARGET, Tablet};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Game, bridge, machine};
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use super::kit;

const BLOCK: &str = "equivalent_rust_2:transmutation_tablet";
const ITEM: &str = "equivalent_rust_2:transmutation_tablet_item";
const MENU: &str = BLOCK;
const TITLE: &str = "Transmutation";
const SIZE: [f32; 2] = [228.0, 202.0];
/// The section of the persistent data that a death keeps, and this mod's part of it.
const KEPT: &str = "PlayerPersisted";
const MOD: &str = "equivalent_rust_2";
/// The hidden last slot: an item that carries the screen's numbers to the client.
const NUMBERS: usize = tablet::SLOTS.len();
/// Who has the tablet open, and as which window. In memory only, so a crash leaves no stale window.
static OPEN: Mutex<Vec<(u128, i32)>> = Mutex::new(Vec::new());
/// ClickType ids: a pickup and a shift-click; every other mode is refused.
const PICKUP: i32 = 0;
const QUICK_MOVE: i32 = 1;
/// The menu's own slots; the player's inventory follows them.
const SLOT_COUNT: usize = NUMBERS + 1;
const CONSUME: usize = 9;

/// What one click changes, applied in one transaction.
#[derive(Default)]
struct Change {
    /// Each place with the stack it must hold now and the one it takes.
    places: Vec<(ItemPlace, Option<ItemStack>, Option<ItemStack>)>,
    /// Stacks that must fit the inventory, or the whole click is refused.
    must: Vec<ItemStack>,
    /// Stacks for the inventory that fall to the feet when they do not fit.
    spare: Vec<ItemStack>,
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, TabletBlock);
    let item = r.item_key(ITEM);
    r.item_part(item, TabletItem);
    r.menu_part(MENU, TabletMenu);
}

struct TabletBlock;

#[mod_api::horizon_part]
impl BlockPart for TabletBlock {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open(host, event.click.player, Some(event.click.pos));
        Some(InteractionResult::Success)
    }
}

struct TabletItem;

#[mod_api::horizon_part]
impl ItemPart for TabletItem {
    /// `onItemUse`: the same on a block. The client answers too, or it uses the item in the air as well.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        open(host, event.player, None);
        Some(InteractionResult::Success)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        open(host, event.player, None);
        Some(InteractionResult::Success)
    }
}

fn windows<T>(change: impl FnOnce(&mut Vec<(u128, i32)>) -> T) -> T {
    change(&mut OPEN.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Opens the screen for `uuid`, then ticks the tablet and shows its pictures.
pub fn open(host: &mut dyn ServerHost, uuid: u128, pos: Option<[i32; 3]>) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let Some(menu) = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == MENU)
    else {
        return;
    };
    let opened = player.open_mod_menu(
        host,
        menu,
        Text::literal(TITLE),
        Vec::new(),
        pos,
        MenuReplace::CloseFirst,
    );
    let Ok(Some(window)) = opened else {
        return;
    };
    windows(|open| open.push((uuid, window)));
    run(host, uuid, window, |game, tablet| {
        let dropped = tablet.tick();
        Some(Change {
            spare: made_all(game, &dropped)?,
            ..Change::default()
        })
    });
}

/// A click in a menu: only the tablet's own menu, only PICKUP and QUICK_MOVE with button 0 or 1.
pub fn clicked(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    slot: i32,
    button: i32,
    mode: i32,
) {
    let Some(menu) = host.menu(uuid, window) else {
        return;
    };
    if !windows(|open| open.contains(&(uuid, window))) {
        return;
    }
    let Ok(slot) = usize::try_from(slot) else {
        return;
    };
    if !matches!(mode, PICKUP | QUICK_MOVE) || !matches!(button, 0 | 1) {
        return;
    }
    let (right, quick) = (button == 1, mode == QUICK_MOVE);
    run(host, uuid, window, |game, tablet| match (slot, quick) {
        (CONSUME, false) => feed(game, tablet, menu),
        (CONSUME, true) => None,
        (FIRST_RESULT..NUMBERS, _) => result(game, tablet, menu, slot, quick),
        (..SLOT_COUNT, _) if slot <= TARGET => input(game, tablet, menu, slot, right, quick),
        (SLOT_COUNT.., _) => inventory(game, tablet, uuid, menu, slot - SLOT_COUNT, right, quick),
        _ => None,
    });
}

/// The menu closed: the player gets the stacks back, all of them or (a dead or absent player, whose
/// data takes no write) none, which then wait in the tablet.
pub fn closed(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    let known = windows(|open| {
        let before = open.len();
        open.retain(|&entry| entry != (uuid, window));
        open.len() != before
    });
    if !known {
        return;
    }
    let Some(game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let Some(player) = game.host.player(uuid) else {
        return;
    };
    let Some(mut tablet) = load(&*game.host, player) else {
        return;
    };
    let items = tablet.close();
    let Some(stacks) = made_all(&game, &items).filter(|stacks| !stacks.is_empty()) else {
        return;
    };
    let _ = game.host.transaction(|host, tx| {
        save(host, player, &tablet)?;
        stacks
            .iter()
            .try_for_each(|stack| give(host, tx, uuid, stack))
    });
}

/// The server stopped: no window is open any more.
pub fn stopped() {
    windows(Vec::clear);
}

/// Loads the tablet, runs `edit` on it, and commits the change with its pictures shown.
fn run(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    edit: impl FnOnce(&mut Game, &mut Tablet) -> Option<Change>,
) {
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let Some(player) = game.host.player(uuid) else {
        return;
    };
    let Some(mut tablet) = load(&*game.host, player) else {
        return;
    };
    tablet.learned = 0;
    if let Some(change) = edit(&mut game, &mut tablet) {
        if change
            .must
            .iter()
            .any(|stack| room(&mut game, uuid, stack) < stack.count())
        {
            return;
        }
        let committed = game.host.transaction(|host, tx| {
            save(host, player, &tablet)?;
            for (place, old, new) in &change.places {
                set(host, tx, place, old.as_ref(), new.as_ref())?;
            }
            for stack in &change.must {
                give(host, tx, uuid, stack)?;
            }
            change
                .spare
                .iter()
                .try_for_each(|stack| give(host, tx, uuid, stack))
        });
        if committed.is_err() {
            return;
        }
        let items = pictures(&game, &tablet);
        let _ = game.host.menu_set_items(uuid, window, items);
    }
}

/// The menu's stacks as the client shows them: the inputs, the target, and the shown results.
fn pictures(game: &Game, tablet: &Tablet) -> Vec<Option<ItemStack>> {
    (0..SLOT_COUNT)
        .map(|slot| match slot {
            CONSUME => None,
            NUMBERS => numbers(game, tablet),
            FIRST_RESULT.. => tablet
                .shown
                .get(slot - FIRST_RESULT)
                .and_then(Option::as_ref)
                .and_then(|item| kit::made(game, item)),
            _ => tablet
                .items
                .get(slot)
                .and_then(Option::as_ref)
                .and_then(|item| kit::made(game, item)),
        })
        .collect()
}

/// The hidden slot's item: energy, lock and the banner, as the screen draws them.
fn numbers(game: &Game, tablet: &Tablet) -> Option<ItemStack> {
    let mut stack = kit::made(game, &Item::new(ITEM, 1))?;
    let lock = match (tablet.fuel_locked, tablet.matter_locked) {
        (true, true) => "Full Lock",
        (true, false) => "Fuel",
        (false, true) => "Matter",
        (false, false) => "No Lock",
    };
    let shown = HashMap::from([
        ("energy".to_string(), thousands(tablet.display_energy())),
        ("lock".to_string(), lock.to_string()),
        ("learned".to_string(), (tablet.learned > 0).to_string()),
    ]);
    bridge::set_custom_data(&mut stack, &shown, None);
    Some(stack)
}

fn thousands(value: i64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// How many of `stack` the player's 36 slots still take.
fn room(game: &mut Game, uuid: u128, stack: &ItemStack) -> u32 {
    let wanted = ItemResource::of(stack);
    let most = kit::seen(game, stack).stack.max_stack_size;
    (0..36)
        .map(|slot| ItemPlace::PlayerSlot { player: uuid, slot }.stack(&mut *game.host))
        .map(|there| match there {
            None => most,
            Some(there) if ItemResource::of(&there) == wanted => most.saturating_sub(there.count()),
            Some(_) => 0,
        })
        .sum()
}

/// Puts `stack` into the inventory; what does not fit falls at the player's feet with the commit.
fn give(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    uuid: u128,
    stack: &ItemStack,
) -> Result<(), ()> {
    let place = ItemPlace::PlayerSlot {
        player: uuid,
        slot: 0,
    };
    let went = place.insert(host, tx, &ItemResource::of(stack), stack.count());
    (went == stack.count()).then_some(()).ok_or(())
}

fn made_all(game: &Game, items: &[Item]) -> Option<Vec<ItemStack>> {
    items.iter().map(|item| kit::made(game, item)).collect()
}

fn load(host: &dyn ServerHost, player: PlayerRef) -> Option<Tablet> {
    let data = player.persistent_data(host)?;
    let own = match data.get(&KEPT.into()) {
        Some(Tag::Compound(kept)) => match kept.get(&MOD.into()) {
            // An unreadable tablet is left alone: a new one would be saved over it.
            Some(Tag::Compound(own)) => Some(machine::load::<Tablet>(own)?),
            _ => None,
        },
        _ => None,
    };
    let mut tablet = own.unwrap_or_else(Tablet::new);
    tablet.items.resize(TARGET + 1, None);
    tablet.shown.resize(RESULT_COUNT, None);
    Some(tablet)
}

/// Saves the tablet with the player, beside what other mods keep there.
fn save(host: &mut dyn ServerHost, player: PlayerRef, tablet: &Tablet) -> Result<(), ()> {
    let mut data = player.persistent_data(host).ok_or(())?;
    let mut kept = match data.get(&KEPT.into()) {
        Some(Tag::Compound(kept)) => kept.clone(),
        _ => Compound::default(),
    };
    let mut own = Compound::default();
    machine::store(&mut own, tablet);
    kept.insert(MOD.into(), Tag::Compound(own));
    data.insert(KEPT.into(), Tag::Compound(kept));
    player.set_persistent_data(host, data).map_err(|_| ())
}

/// Writes `new` into `place` if it still holds `old`; false, and nothing changed, otherwise.
fn set(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    place: &ItemPlace,
    old: Option<&ItemStack>,
    new: Option<&ItemStack>,
) -> Result<(), ()> {
    if place.stack(host).as_ref() != old {
        return Err(());
    }
    if let Some(old) = old
        && place.extract(host, tx, &ItemResource::of(old), old.count()) != old.count()
    {
        return Err(());
    }
    if let Some(new) = new
        && place.insert(host, tx, &ItemResource::of(new), new.count()) != new.count()
    {
        return Err(());
    }
    Ok(())
}

/// `item.pickup` of a menu slot: the cursor and the slot trade, as vanilla's left and right click
/// do. False when nothing changed. `accepts` says whether the slot takes the cursor's item.
fn pickup(slot: &mut Option<Item>, cursor: &mut Option<Item>, right: bool, accepts: bool) -> bool {
    let Some(mut held) = cursor.take() else {
        let Some(mut item) = slot.take() else {
            return false;
        };
        let take = if right {
            item.stack.count.div_ceil(2)
        } else {
            item.stack.count
        };
        *cursor = Some(item.with_count(take));
        item.stack.count -= take;
        if item.stack.count > 0 {
            *slot = Some(item);
        }
        return true;
    };
    match slot.take() {
        None if accepts => {
            let put = if right {
                1
            } else {
                held.stack.count.min(held.stack.max_stack_size)
            };
            *slot = Some(held.with_count(put));
            held.stack.count -= put;
            if held.stack.count > 0 {
                *cursor = Some(held);
            }
            true
        }
        Some(mut there) if there.same(&held) => {
            let put = (if right { 1 } else { held.stack.count }).min(there.room());
            if put == 0 {
                *slot = Some(there);
                *cursor = Some(held);
                return false;
            }
            there.stack.count += put;
            held.stack.count -= put;
            *slot = Some(there);
            if held.stack.count > 0 {
                *cursor = Some(held);
            }
            true
        }
        Some(there) if accepts && !right && held.stack.count <= held.stack.max_stack_size => {
            *slot = Some(held);
            *cursor = Some(there);
            true
        }
        other => {
            *slot = other;
            *cursor = Some(held);
            false
        }
    }
}

/// The cursor as an engine stack and as an item, read once per click.
fn read_cursor(game: &mut Game, menu: MenuRef) -> (Option<ItemStack>, Option<Item>) {
    let raw = menu.cursor().stack(&mut *game.host);
    let item = raw.as_ref().map(|stack| kit::seen(game, stack));
    (raw, item)
}

/// Feeds the whole cursor stack into the consume slot.
fn feed(game: &mut Game, tablet: &mut Tablet, menu: MenuRef) -> Option<Change> {
    let (raw, item) = read_cursor(game, menu);
    let item = item?;
    if tablet.feed(&item) == 0 {
        return None;
    }
    let dropped = tablet.tick();
    Some(Change {
        places: vec![(menu.cursor(), raw, None)],
        spare: made_all(game, &dropped)?,
        ..Change::default()
    })
}

/// A click on an input or the target: PICKUP trades with the cursor, QUICK_MOVE gives it to the inventory.
fn input(
    game: &mut Game,
    tablet: &mut Tablet,
    menu: MenuRef,
    index: usize,
    right: bool,
    quick: bool,
) -> Option<Change> {
    if quick {
        let item = tablet.items.get_mut(index)?.take()?;
        let must = vec![kit::made(game, &item)?];
        let dropped = tablet.tick();
        return Some(Change {
            must,
            spare: made_all(game, &dropped)?,
            ..Change::default()
        });
    }
    let (raw, mut held) = read_cursor(game, menu);
    let accepts = held
        .as_ref()
        .is_none_or(|item| tablet.slot_accepts_input(item.id()));
    let mut slot = tablet.items.get_mut(index)?.take();
    let changed = pickup(&mut slot, &mut held, right, accepts);
    tablet.items[index] = slot;
    if !changed {
        return None;
    }
    let new = held
        .as_ref()
        .map(|item| kit::made(game, item))
        .unwrap_or(None);
    if held.is_some() && new.is_none() {
        return None;
    }
    let dropped = tablet.tick();
    Some(Change {
        places: vec![(menu.cursor(), raw, new)],
        spare: made_all(game, &dropped)?,
        ..Change::default()
    })
}

/// A click on a result: take one with an empty cursor or merge one onto the same item; a shift-click
/// needs room in the inventory for it first. `take_result` runs on a clone, saved only with the commit.
fn result(
    game: &mut Game,
    tablet: &mut Tablet,
    menu: MenuRef,
    slot: usize,
    quick: bool,
) -> Option<Change> {
    let (raw, held) = read_cursor(game, menu);
    let mut next = tablet.clone();
    let (item, mut dropped) = next.take_result(slot)?;
    dropped.extend(next.tick());
    let picture = kit::made(game, &item.with_count(1))?;
    let mut change = Change {
        spare: made_all(game, &dropped)?,
        ..Change::default()
    };
    if quick {
        change.must.push(picture);
    } else {
        let new = match held {
            None => picture,
            Some(held) if held.same(&item) && held.room() >= 1 => {
                kit::made(game, &held.with_count(held.stack.count + 1))?
            }
            Some(_) => return None,
        };
        change.places.push((menu.cursor(), raw, Some(new)));
    }
    *tablet = next;
    Some(change)
}

/// A click on the player's inventory: PICKUP as usual, QUICK_MOVE into the first input that takes it.
fn inventory(
    game: &mut Game,
    tablet: &mut Tablet,
    uuid: u128,
    menu: MenuRef,
    index: usize,
    right: bool,
    quick: bool,
) -> Option<Change> {
    let place = ItemPlace::PlayerSlot {
        player: uuid,
        slot: inventory_slot(index)?,
    };
    let raw = place.stack(&mut *game.host);
    let mut moving = raw.as_ref().map(|stack| kit::seen(game, stack));
    let (cursor_raw, mut held) = read_cursor(game, menu);
    if quick {
        let accepts = moving
            .as_ref()
            .is_some_and(|item| tablet.slot_accepts_input(item.id()));
        if !accepts {
            return None;
        }
        // Matching stacks first, then empty inputs; a different stack is never swapped into.
        for merge in [true, false] {
            for slot in tablet.items.iter_mut().take(TARGET) {
                let fits = match (merge, slot.as_ref()) {
                    (true, Some(there)) => moving.as_ref().is_some_and(|m| there.same(m)),
                    (false, None) => true,
                    _ => false,
                };
                if fits {
                    pickup(slot, &mut moving, false, true);
                }
            }
        }
        if moving.as_ref().map(|m| m.stack.count) == raw.as_ref().map(ItemStack::count) {
            return None;
        }
        let new = moving
            .as_ref()
            .map(|item| kit::made(game, item))
            .unwrap_or(None);
        if moving.is_some() && new.is_none() {
            return None;
        }
        let dropped = tablet.tick();
        return Some(Change {
            places: vec![(place, raw, new)],
            spare: made_all(game, &dropped)?,
            ..Change::default()
        });
    }
    let mut source = moving.take();
    let changed = pickup(&mut source, &mut held, right, true);
    if !changed {
        return None;
    }
    let slot_new = source
        .as_ref()
        .map(|item| kit::made(game, item))
        .unwrap_or(None);
    let cursor_new = held
        .as_ref()
        .map(|item| kit::made(game, item))
        .unwrap_or(None);
    if (source.is_some() && slot_new.is_none()) || (held.is_some() && cursor_new.is_none()) {
        return None;
    }
    let mut change = Change::default();
    change.places.push((place, raw, slot_new));
    change.places.push((menu.cursor(), cursor_raw, cursor_new));
    Some(change)
}

/// The inventory slot a menu slot `slot` (counted from the menu's own) shows, as `ItemPlace::PlayerSlot`.
fn inventory_slot(index: usize) -> Option<i32> {
    match index {
        0..27 => i32::try_from(index + 9).ok(),
        27..36 => i32::try_from(index - 27).ok(),
        _ => None,
    }
}

struct TabletMenu;

#[mod_api::horizon_part]
impl MenuPart for TabletMenu {
    /// Every click is the mod's own (`clicked`); this only keeps the client from predicting one.
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = false;
        }
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let places = tablet::SLOTS.map(|(_, x, y, _)| [x as f32, y as f32]);
        let mut screen = kit::screen(SIZE, &places, [35.0, 123.0]);
        // The numbers' slot is off the screen: the engine opens no screen with an unplaced slot.
        screen.slots.push(Some([-9999.0, -9999.0]));
        screen.own_labels = true;
        Some(screen)
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let texture = "equivalent_rust_2:gui/transmute";
        let mut page = Page::new(event.draw, event.origin, texture, SIZE);
        page.text(TITLE, [28.0, 6.0], LABEL);
        let menu = host.screen_menu();
        let Some(stack) = menu.and_then(|menu| menu.slot(host, NUMBERS)).flatten() else {
            return;
        };
        let shown = bridge::custom_data(&stack);
        let text = |key: &str| shown.get(key).map_or("", String::as_str);
        page.text(text("lock"), [110.0, 6.0], LABEL);
        page.text(&format!("EMC: {}", text("energy")), [6.0, 106.0], LABEL);
        // shortcut: the banner stays until the next click, the original's fades after 60 frames.
        if text("learned") == "true" {
            for (letter, y) in ["L", "e", "a", "r", "n", "e", "d"].iter().zip(0u8..) {
                page.text(letter, [99.0, 36.0 + 8.0 * f32::from(y)], LABEL);
            }
            page.text("!", [107.0, 92.0], LABEL);
        }
    }
}
