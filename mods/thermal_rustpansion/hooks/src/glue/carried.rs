//! Satchels and florbs. A satchel's contents live in its own stack (custom data), so closing, dropping
//! and logging out keep them. Every click saves the satchel in the hand it was opened from, and only if
//! that hand still holds the same stack; the item moves in the same transaction as its save, so nothing
//! is lost or doubled. A florb thrown places one source block of its fluid where it lands.

use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Game, Stack, bridge};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use thermal::carried::{self, Tier};

/// The custom data key a satchel keeps its contents under, as JSON.
const KEY: &str = "thermal_rustpansion:satchel";
/// The custom data key a florb keeps its fluid under.
const FLUID: &str = "thermal_rustpansion:fluid";
/// The custom data keys of a satchel's owner: the owner's uuid and name. Both empty when unsecured.
const OWNER: &str = "owner";
const OWNER_NAME: &str = "owner_name";
/// The menu for a slot count: a menu's slot count is fixed, so each count has its own file
/// (`horizon/menu/satchel_N.json`).
fn menu_id(slots: usize) -> String {
    format!("thermal_rustpansion:satchel_{slots}")
}
/// The holding enchantment, as the engine names it.
const HOLDING: &str = "thermal_rustpansion:holding";
const TITLE: &str = "Satchel";
const AIR: &str = "minecraft:air";
const PICKUP: i32 = 0;
const SNOWBALL: &str = "minecraft:snowball";
/// The power a florb is thrown with (the snowball's).
const THROW: f32 = 1.5;

/// The windows open on a satchel: (player, window, the hand it was opened from). In memory only.
static OPEN: Mutex<Vec<(u128, i32, Hand)>> = Mutex::new(Vec::new());

/// A thrown florb in the air: the projectile, its level and thrower, the florb it stands for (one item).
struct Flight {
    entity: EntityRef,
    level: LevelRef,
    owner: u128,
    florb: Stack,
}

static FLIGHTS: Mutex<Vec<Flight>> = Mutex::new(Vec::new());

fn flights() -> MutexGuard<'static, Vec<Flight>> {
    FLIGHTS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A satchel's slot in the custom data.
#[derive(Serialize, Deserialize)]
struct Saved {
    item: String,
    count: u32,
    damage: u32,
    extra: Option<String>,
}

/// The satchel's contents, `slots` long. None when the custom data cannot be read: then nothing is written.
fn load(game: &Game, held: &ItemStack, slots: usize) -> Option<Vec<Option<Stack>>> {
    let mut contents = match bridge::custom_data_text(game.stack(held).extra.as_deref()).remove(KEY)
    {
        None => Vec::new(),
        Some(text) => ::serde_json::from_str::<Vec<Option<Saved>>>(&text)
            .ok()?
            .into_iter()
            .map(|slot| {
                slot.map(|saved| Stack {
                    item: saved.item,
                    count: saved.count,
                    damage: saved.damage,
                    extra: saved.extra,
                })
            })
            .collect(),
    };
    // A longer list would lose its tail on the next save.
    if contents.len() > slots {
        return None;
    }
    contents.resize(slots, None);
    Some(contents)
}

/// The satchel `held` with `contents` written into its custom data.
fn pack(game: &Game, held: &ItemStack, contents: &[Option<Stack>]) -> Option<ItemStack> {
    let saved: Vec<Option<Saved>> = contents
        .iter()
        .map(|slot| {
            slot.as_ref().map(|stack| Saved {
                item: stack.item.clone(),
                count: stack.count,
                damage: stack.damage,
                extra: stack.extra.clone(),
            })
        })
        .collect();
    let json = ::serde_json::to_string(&saved).ok()?;
    tag(game, held, &HashMap::from([(KEY.into(), json)]))
}

/// The satchel `held` with `entries` written into its custom data; its other entries (contents, owner) stay.
fn tag(game: &Game, held: &ItemStack, entries: &HashMap<String, String>) -> Option<ItemStack> {
    let mut stack = game.engine(&game.stack(held))?;
    bridge::set_custom_data(&mut stack, entries, None);
    Some(stack)
}

/// The satchel's owner as (uuid text, name). None when unsecured.
fn owner_of(held: &ItemStack) -> Option<(String, String)> {
    let mut data = bridge::custom_data(held);
    let owner = data.remove(OWNER).filter(|owner| !owner.is_empty())?;
    Some((owner, data.remove(OWNER_NAME).unwrap_or_default()))
}

/// Says `line` in chat to `uuid`.
fn tell(host: &mut dyn ServerHost, uuid: u128, line: &str) {
    if let Some(player) = host.player(uuid) {
        let _ = player.tell(host, Text::literal(line));
    }
}

/// A sneak right click on the satchel in `hand`: an unsecured one becomes the player's, the owner's own
/// becomes unsecured, and anyone else's is refused.
fn secure(game: &mut Game, place: &ItemPlace, held: &ItemStack, uuid: u128) {
    let me = uuid.to_string();
    let name = match game.host.player(uuid) {
        Some(player) => player.name(&*game.host).unwrap_or_default(),
        None => String::new(),
    };
    let (entries, line) = match owner_of(held) {
        None => (
            HashMap::from([(OWNER.to_string(), me), (OWNER_NAME.to_string(), name)]),
            "Satchel secured to you.".to_string(),
        ),
        Some((owner, _)) if owner == me => (
            HashMap::from([
                (OWNER.to_string(), String::new()),
                (OWNER_NAME.to_string(), String::new()),
            ]),
            "Satchel unsecured.".to_string(),
        ),
        Some((_, owner_name)) => {
            return tell(
                &mut *game.host,
                uuid,
                &format!("Satchel belongs to {owner_name}."),
            );
        }
    };
    let Some(new) = tag(game, held, &entries) else {
        return;
    };
    let committed = game
        .host
        .transaction(|host, tx| set(host, tx, place, Some(held), Some(&new)));
    if committed.is_ok() {
        tell(&mut *game.host, uuid, &line);
    }
}

/// The engine form of a slot's stack: None for an empty slot, None overall when it cannot be made.
fn raw(game: &Game, slot: &Option<Stack>) -> Option<Option<ItemStack>> {
    match slot {
        None => Some(None),
        Some(stack) => game.engine(stack).map(Some),
    }
}

fn same(a: &Stack, b: &Stack) -> bool {
    a.item == b.item && a.damage == b.damage && a.extra == b.extra
}

/// Vanilla's left or right click between a slot and the cursor (right: one, or half). False, and
/// nothing changed, when the click does nothing. `most` is the stack size of the item.
fn trade(slot: &mut Option<Stack>, cursor: &mut Option<Stack>, right: bool, most: u32) -> bool {
    match (slot.take(), cursor.take()) {
        (None, None) => false,
        (Some(there), None) => {
            let take = if right {
                there.count.div_ceil(2)
            } else {
                there.count
            };
            let left = there.count - take;
            *cursor = Some(Stack {
                count: take,
                ..there.clone()
            });
            if left > 0 {
                *slot = Some(Stack {
                    count: left,
                    ..there
                });
            }
            true
        }
        (None, Some(held)) => {
            let put = if right { 1 } else { held.count.min(most) };
            let left = held.count - put;
            *slot = Some(Stack {
                count: put,
                ..held.clone()
            });
            if left > 0 {
                *cursor = Some(Stack {
                    count: left,
                    ..held
                });
            }
            true
        }
        (Some(there), Some(held)) if same(&there, &held) => {
            let want = if right { 1 } else { held.count };
            let put = want.min(most.saturating_sub(there.count));
            if put == 0 {
                *slot = Some(there);
                *cursor = Some(held);
                return false;
            }
            *slot = Some(Stack {
                count: there.count + put,
                ..there
            });
            let left = held.count - put;
            if left > 0 {
                *cursor = Some(Stack {
                    count: left,
                    ..held
                });
            }
            true
        }
        (Some(there), Some(held)) if !right && held.count <= most => {
            *slot = Some(held);
            *cursor = Some(there);
            true
        }
        (there, held) => {
            *slot = there;
            *cursor = held;
            false
        }
    }
}

/// The player's inventory slot for index 0..36 of a menu's inventory part.
fn inventory_slot(index: usize) -> Option<i32> {
    match index {
        0..27 => i32::try_from(index + 9).ok(),
        27..36 => i32::try_from(index - 27).ok(),
        _ => None,
    }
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
    // Not an extract and insert: those leave a creative player's hand as it was.
    if let (Some(old), Some(new)) = (old, new)
        && old.item() == new.item()
        && old.count() == new.count()
    {
        let edited = place.edit(host, tx, |stack| *stack = new.clone());
        return edited.then_some(()).ok_or(());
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

/// The hand a window of `uuid` was opened from, if the window is a satchel's.
fn hand_open(uuid: u128, window: i32) -> Option<Hand> {
    OPEN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|entry| entry.0 == uuid && entry.1 == window)
        .map(|entry| entry.2)
}

/// The satchel's slots as the client shows them. A picture over its max damage would make
/// `menu_set_items` refuse the whole menu, so it shows empty (its stack is still saved).
fn pictures(game: &Game, contents: &[Option<Stack>]) -> Vec<Option<ItemStack>> {
    contents
        .iter()
        .map(|slot| {
            slot.as_ref()
                .and_then(|stack| game.engine(stack))
                .filter(|picture| {
                    let max = game.host.max_damage(picture.item()).unwrap_or(0);
                    picture.damage() <= max
                })
        })
        .collect()
}

/// Opens the satchel in `hand` for `uuid` and shows what it holds. Nothing opens if the contents
/// cannot be read.
fn open(host: &mut dyn ServerHost, uuid: u128, hand: Hand) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let Some(held) = place.stack(&mut *game.host) else {
        return;
    };
    let Some(tier) = tier_of_item(&game, &held) else {
        return;
    };
    if game.is_sneaking() {
        return secure(&mut game, &place, &held, uuid);
    }
    if let Some((owner, owner_name)) = owner_of(&held)
        && owner != uuid.to_string()
    {
        return tell(
            &mut *game.host,
            uuid,
            &format!("Satchel belongs to {owner_name}."),
        );
    }
    let slots = tier.slots(holding_of(&held));
    let Some(contents) = load(&game, &held, slots) else {
        return;
    };
    let wanted = menu_id(slots);
    let Some(menu) = game
        .host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(game.host) == wanted)
    else {
        return;
    };
    let opened = player.open_mod_menu(
        game.host,
        menu,
        Text::literal(TITLE),
        Vec::new(),
        None,
        MenuReplace::CloseFirst,
    );
    let Ok(Some(window)) = opened else {
        return;
    };
    {
        // One satchel window a player: a reopen replaces the old one's entry.
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        open.retain(|entry| entry.0 != uuid);
        open.push((uuid, window, hand));
    }
    let items = pictures(&game, &contents);
    let _ = game.host.menu_set_items(uuid, window, items);
}

fn tier_of_item(game: &Game, held: &ItemStack) -> Option<Tier> {
    carried::tier_of(&game.item_id(held.item()))
}

/// The holding enchantment's level on a satchel; 0 for none.
fn holding_of(held: &ItemStack) -> i32 {
    held.enchantments()
        .iter()
        .find(|(id, _)| id == HOLDING)
        .map_or(0, |(_, level)| i32::try_from(*level).unwrap_or(0))
}

/// A place, what it held and what it is to hold.
type Edit = (ItemPlace, Option<ItemStack>, Option<ItemStack>);

/// What a click on slot `index` of the player's own part of a carried item's window changes: that
/// slot and the cursor. None when it changes nothing, on `held` itself (the item the window is of,
/// which never moves) and on an item `allowed` refuses.
pub(super) fn slot_edits(
    game: &mut Game,
    uuid: u128,
    cursor: ItemPlace,
    index: usize,
    right: bool,
    held: &ItemStack,
    allowed: impl Fn(&str) -> bool,
) -> Option<Vec<Edit>> {
    let there_place = ItemPlace::PlayerSlot {
        player: uuid,
        slot: inventory_slot(index)?,
    };
    let cursor_raw = cursor.stack(&mut *game.host);
    let there_raw = there_place.stack(&mut *game.host);
    if there_raw.as_ref() == Some(held) {
        return None;
    }
    let mut cursor_now = cursor_raw.as_ref().map(|stack| game.stack(stack));
    let mut there = there_raw.as_ref().map(|stack| game.stack(stack));
    if there.as_ref().is_some_and(|stack| !allowed(&stack.item)) {
        return None;
    }
    let most = cursor_now
        .as_ref()
        .or(there.as_ref())
        .and_then(|stack| game.key(&stack.item))
        .and_then(|key| game.host.max_stack_size(key))
        .unwrap_or(64);
    if !trade(&mut there, &mut cursor_now, right, most) {
        return None;
    }
    let there_new = raw(game, &there)?;
    let cursor_new = raw(game, &cursor_now)?;
    Some(vec![
        (there_place, there_raw, there_new),
        (cursor, cursor_raw, cursor_new),
    ])
}

/// Makes every edit, or none when a place no longer holds what it did.
pub(super) fn commit(game: &mut Game, edits: &[Edit]) -> bool {
    game.host
        .transaction(|host, tx| {
            edits
                .iter()
                .try_for_each(|(place, old, new)| set(host, tx, place, old.as_ref(), new.as_ref()))
        })
        .is_ok()
}

/// A click in a satchel's window: only PICKUP with button 0 or 1. The satchel in use never moves:
/// its own slot is refused, and so is any click that would take it onto the cursor.
pub fn clicked(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    slot: i32,
    button: i32,
    mode: i32,
) {
    let Some(hand) = hand_open(uuid, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(slot) else {
        return;
    };
    if mode != PICKUP || !matches!(button, 0 | 1) {
        return;
    }
    let Some(menu) = host.menu(uuid, window) else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let Some(held) = place.stack(&mut *game.host) else {
        return;
    };
    let Some(tier) = tier_of_item(&game, &held) else {
        return;
    };
    let slots = tier.slots(holding_of(&held));
    let Some(mut contents) = load(&game, &held, slots) else {
        return;
    };
    let cursor = menu.cursor();
    let cursor_raw = cursor.stack(&mut *game.host);
    let mut cursor_now = cursor_raw.as_ref().map(|stack| game.stack(stack));
    if cursor_raw.as_ref() == Some(&held) {
        return;
    }
    let right = button == 1;
    let mut edits = Vec::new();
    if slot < slots {
        // A satchel never takes a satchel.
        if let Some(item) = &cursor_now
            && !carried::accepts(&item.item)
        {
            return;
        }
        let most = cursor_now
            .as_ref()
            .or(contents[slot].as_ref())
            .and_then(|stack| game.key(&stack.item))
            .and_then(|key| game.host.max_stack_size(key))
            .unwrap_or(64);
        if !trade(&mut contents[slot], &mut cursor_now, right, most) {
            return;
        }
        let Some(cursor_new) = raw(&game, &cursor_now) else {
            return;
        };
        edits.push((cursor, cursor_raw, cursor_new));
    } else {
        let Some(index) = slot.checked_sub(slots) else {
            return;
        };
        let Some(moved) = slot_edits(
            &mut game,
            uuid,
            cursor,
            index,
            right,
            &held,
            carried::accepts,
        ) else {
            return;
        };
        edits = moved;
    }
    let Some(new_held) = pack(&game, &held, &contents) else {
        return;
    };
    // The satchel is saved first: its set re-checks that the hand still holds this stack.
    let mut writes = vec![(place, Some(held.clone()), Some(new_held))];
    writes.extend(edits);
    if !commit(&mut game, &writes) {
        return;
    }
    let items = pictures(&game, &contents);
    let _ = game.host.menu_set_items(uuid, window, items);
}

/// The window closed: it is no longer a satchel's. The contents stay in the satchel.
pub fn closed(uuid: u128, window: i32) {
    OPEN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retain(|entry| (entry.0, entry.1) != (uuid, window));
}

/// Whether a flying florb needs its impact reported: only while one flies.
pub fn hears() -> bool {
    !flights().is_empty()
}

/// `projectile_impact`: a florb lands and places one source block of its fluid where it hit. The
/// vanilla hit is cancelled. A florb that cannot be placed drops back where it landed.
pub fn impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    let Some(projectile) = host.entity(event.projectile) else {
        return;
    };
    let found = {
        let mut list = flights();
        let index = list.iter().position(|flight| flight.entity == projectile);
        index.map(|index| list.swap_remove(index))
    };
    let Some(flight) = found else {
        return;
    };
    event.cancelled = true;
    let cell = if event.entity.is_some() {
        event.at.map(|c| c.floor() as i32)
    } else {
        std::array::from_fn(|i| event.block[i] + event.face[i])
    };
    let mut game = Game::at(&mut *host, flight.level).with_player(flight.owner, None);
    let fluid = fluid_of(&flight.florb).unwrap_or_default();
    let placed = game.native_block(cell) == AIR && game.set_block(cell, &fluid);
    if !placed {
        game.pop_resource(cell, flight.florb);
    }
    flight.entity.discard(&mut *game.host);
}

/// The fluid a florb holds: its custom data, if it is a florb at all.
fn fluid_of(florb: &Stack) -> Option<String> {
    if !carried::is_florb(&florb.item) {
        return None;
    }
    bridge::custom_data_text(florb.extra.as_deref()).remove(FLUID)
}

/// Throws the florb held in `hand`: one is spent and a snowball flies on, as the florb's fluid.
fn throw(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> bool {
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let Some(held) = place.stack(&mut *host) else {
        return false;
    };
    let Some(game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return false;
    };
    let florb = game.stack(&held);
    if fluid_of(&florb).is_none() {
        return false;
    }
    let Ok(kind) = Identifier::parse(SNOWBALL) else {
        return false;
    };
    let Some(snowball) = game.engine(&Stack {
        item: SNOWBALL.into(),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return false;
    };
    let Some(thrower) = game.host.player(uuid).map(|p| LivingRef::new(p.entity())) else {
        return false;
    };
    let Some(entity) = game
        .host
        .spawn_projectile_from_rotation(thrower, &kind, &snowball, 0.0, THROW, 0.0)
        .map(|projectile| projectile.entity())
    else {
        return false;
    };
    let mut spent = florb.clone();
    spent.count -= 1;
    let new_held = if spent.count == 0 {
        None
    } else {
        game.engine(&spent)
    };
    let committed = game
        .host
        .transaction(|host, tx| set(host, tx, &place, Some(&held), new_held.as_ref()));
    if committed.is_err() {
        entity.discard(&mut *game.host);
        return false;
    }
    let level = game.level;
    flights().push(Flight {
        entity,
        level,
        owner: uuid,
        florb: Stack { count: 1, ..florb },
    });
    true
}

/// The menu of this many slots, laid out as a chest of 9 a row.
struct SatchelMenu(usize);

const CHEST: &str = "minecraft:gui/container/generic_54";
/// The rows the chest sheet draws.
const SHEET_ROWS: usize = 6;

#[mod_api::horizon_part]
impl MenuPart for SatchelMenu {
    /// Every click is the mod's own (`clicked`); this only keeps the client from predicting one.
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = false;
        }
    }

    // Without a screen the client lists none of the menu's slots.
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let rows = self.0.div_ceil(9) as f32;
        Some(Screen {
            width: 176.0,
            height: 114.0 + 18.0 * rows,
            slots: (0..self.0)
                .map(|i| Some([8.0 + 18.0 * (i % 9) as f32, 18.0 + 18.0 * (i / 9) as f32]))
                .collect(),
            inventory_x: 8.0,
            inventory_y: 31.0 + 18.0 * rows,
            ..Screen::default()
        })
    }

    // shortcut: the 1-slot creative satchel shows a row of 9 squares; draw its own sheet if it matters.
    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let rows = self.0.div_ceil(9);
        let shown = 17.0 + 18.0 * rows.min(SHEET_ROWS) as f32;
        let mut page = Page::new(event.draw, event.origin, CHEST, [176.0, shown]);
        let extra = 18.0 * rows.saturating_sub(SHEET_ROWS) as f32;
        page.part([0.0, shown], [0.0, 17.0], [176.0, extra]);
        page.part([0.0, shown + extra], [0.0, 126.0], [176.0, 96.0]);
    }
}

/// One satchel tier: right click opens its contents.
struct SatchelItem;

#[mod_api::horizon_part]
impl ItemPart for SatchelItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        open(host, event.player, event.hand);
        Some(InteractionResult::Success)
    }
}

/// A florb: right click throws it when it holds a fluid; an empty one is just an item.
struct FlorbItem;

#[mod_api::horizon_part]
impl ItemPart for FlorbItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        throw(host, event.player, event.hand).then_some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for slots in carried::MENU_SIZES {
        r.menu_part(&menu_id(slots), SatchelMenu(slots));
    }
    for name in [
        "satchel_creative",
        "satchel_basic",
        "satchel_hardened",
        "satchel_reinforced",
        "satchel_resonant",
    ] {
        let item = r.item_key(&format!("thermal_rustpansion:{name}"));
        r.item_part(item, SatchelItem);
    }
    for name in ["florb", "florb_magmatic"] {
        let id = format!("thermal_rustpansion:{name}");
        let item = r.item_key(&id);
        // The creative tab's florbs are built by key.
        rekkit_hooks::game::remember(&id, item);
        r.item_part(item, FlorbItem);
    }
}

/// The server stopped: no window is open and no florb flies.
pub fn stopped() {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner).clear();
    flights().clear();
}
