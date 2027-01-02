//! The open screens, on the server. Every slot is a picture that the engine moves nothing in: a click comes here,
//! changes the block, the network or the cursor, and the pictures are sent again.

use super::craft::{self, Encoded};
use super::devices::{self, Device, device, own, takes};
use super::layout::{
    self, ADD, BACKSPACE, BEGIN, FULL, MENUS, MODE, NEXT, ORDER, PREVIOUS, PRIORITY, REDSTONE,
    Role, SCROLL, SORT, STEPS, TYPED, VIEW, layout,
};
use super::net::{self, Access, Net};
use super::stores::{read_cell, set_slot, slots, write_cell};
use super::{id, item_of, max_stack, name_of, stack_of};
use ae::item::{Item, Stack};
use ae::network::Pos;
use ae::storage::Kinds;
use mod_api::*;
use rekkit_hooks::{Game, bridge, machine};
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

const PICKUP: i32 = 0;
const QUICK_MOVE: i32 = 1;
/// The most characters of a search or a name.
const TEXT: usize = 15;
/// How far a player may be from the block, squared.
const REACH: f64 = 64.0;
/// Ticks before a screen that follows another opens: the engine must close the first.
const NEXT_IN: u8 = 2;
/// The controller's own key, by which it knows its terminals.
const KEY: &str = "key";

/// What to open.
#[derive(Clone)]
pub struct Opening {
    pub menu: &'static str,
    pub at: Pos,
    /// From afar, by a wireless terminal.
    pub remote: bool,
    /// What the crafting screen asks for.
    pub item: Option<Item>,
    /// The screen to go back to.
    pub back: &'static str,
}

impl Opening {
    pub fn new(menu: &'static str, at: Pos) -> Self {
        Self {
            menu,
            at,
            remote: false,
            item: None,
            back: menu,
        }
    }
}

struct Window {
    player: u128,
    id: i32,
    what: Opening,
    /// The search, or a name.
    text: String,
    scroll: usize,
    /// 0 by name, 1 by count, 2 by priority.
    sort: u8,
    down: bool,
    /// 0 all, 1 stored, 2 craftable.
    view: u8,
    count: i64,
    page: usize,
    list: Vec<Stack>,
    /// The state of the network that `list` shows.
    version: u64,
    shown: Vec<Option<ItemStack>>,
}

static OPEN: Mutex<Vec<Window>> = Mutex::new(Vec::new());
static NEXT_ONES: Mutex<Vec<(u8, u128, Opening)>> = Mutex::new(Vec::new());

fn windows<R>(f: impl FnOnce(&mut Vec<Window>) -> R) -> R {
    f(&mut OPEN.lock().unwrap_or_else(PoisonError::into_inner))
}

fn later<R>(f: impl FnOnce(&mut Vec<(u8, u128, Opening)>) -> R) -> R {
    f(&mut NEXT_ONES.lock().unwrap_or_else(PoisonError::into_inner))
}

pub fn stopped() {
    windows(Vec::clear);
    later(Vec::clear);
}

pub fn open(host: &mut dyn ServerHost, player: u128, what: Opening) {
    let name = id(what.menu);
    let Some(who) = host.player(player) else {
        return;
    };
    let keys = host.menu_keys();
    let Some(key) = keys.into_iter().find(|key| key.id(host) == name) else {
        log::error!("no menu {name}");
        return;
    };
    let title = Text::literal("");
    let opened = who.open_mod_menu(host, key, title, Vec::new(), None, MenuReplace::CloseFirst);
    let Ok(Some(window)) = opened else {
        return;
    };
    let old = windows(|all| {
        all.iter()
            .find(|w| w.player == player)
            .map(|w| (w.sort, w.down, w.view))
    });
    let (sort, down, view) = old.unwrap_or_default();
    windows(|all| {
        all.retain(|w| w.player != player);
        all.push(Window {
            player,
            id: window,
            what,
            text: String::new(),
            scroll: 0,
            sort,
            down,
            view,
            count: 1,
            page: 0,
            list: Vec::new(),
            version: 0,
            shown: Vec::new(),
        });
    });
    act(host, player, window, |game, w| {
        w.count = match w.what.menu {
            PRIORITY => i64::from(device(game, w.what.at).priority),
            "emitter" => device(game, w.what.at).limit,
            _ => 1,
        };
        if w.what.menu == "preformatter" {
            w.text = device(game, w.what.at).name;
        }
    });
}

/// Closes the player's screen and opens another a moment later.
fn follow(game: &mut Game, player: u128, what: Opening) {
    game.host.close_menu(player);
    later(|all| all.push((NEXT_IN, player, what)));
}

/// Runs `f` on an open window and shows what changed.
fn act(host: &mut dyn ServerHost, player: u128, id: i32, f: impl FnOnce(&mut Game, &mut Window)) {
    let found = windows(|all| {
        let i = all.iter().position(|w| w.player == player && w.id == id)?;
        Some(all.swap_remove(i))
    });
    let Some(mut window) = found else { return };
    let level = host.player(player).and_then(|p| p.level(&*host));
    let Some(level) = level else { return };
    let mut game = Game::at(host, level).with_player(player, None);
    f(&mut game, &mut window);
    show(&mut game, &mut window);
    windows(|all| all.push(window));
}

/// Once a tick: opens what waits, closes what is out of reach, and shows what changed.
pub fn tick(host: &mut dyn ServerHost) {
    let due = later(|all| {
        for one in all.iter_mut() {
            one.0 = one.0.saturating_sub(1);
        }
        let due: Vec<_> = all.iter().filter(|one| one.0 == 0).cloned().collect();
        all.retain(|one| one.0 > 0);
        due
    });
    for (_, player, what) in due {
        open(host, player, what);
    }
    let all: Vec<(u128, i32)> = windows(|all| all.iter().map(|w| (w.player, w.id)).collect());
    for (player, id) in all {
        act(host, player, id, |game, w| {
            let feet = game.feet().unwrap_or_default();
            let far: f64 = (0..3)
                .map(|i| (feet[i] - f64::from(w.what.at[i]) - 0.5).powi(2))
                .sum();
            let gone = name_of(&game.native_block(w.what.at)).is_none();
            if gone || !w.what.remote && far > REACH {
                game.host.close_menu(player);
            }
        });
    }
}

pub fn closed(host: &mut dyn ServerHost, player: u128, id: i32) {
    let known = windows(|all| {
        let i = all.iter().position(|w| w.player == player && w.id == id)?;
        Some(all.swap_remove(i))
    });
    let Some(window) = known else { return };
    // These hold an item only while a player works with it.
    if !matches!(window.what.menu, "controller" | "encoder") {
        return;
    }
    let level = host.player(player).and_then(|p| p.level(&*host));
    let Some(level) = level else { return };
    let mut game = Game::at(host, level).with_player(player, None);
    let at = window.what.at;
    for (slot, stack) in (0..).zip(slots(&game, at)) {
        if let Some(stack) = stack
            && set_slot(&mut game, at, slot, None)
        {
            game.give(&item_of(&stack.item, stack.count));
        }
    }
}

/// Works with what the window's list shows: a chest's own cell, or the whole network.
fn stored<R>(
    game: &mut Game,
    what: &Opening,
    f: impl FnOnce(&mut Access<'_, '_, '_>) -> R,
) -> Option<R> {
    if what.menu == "chest" {
        return net::chest(game, what.at, f);
    }
    net::with(game, what.at, |game, net| {
        net.on.then(|| net.storage(game, f))
    })?
}

/// The grid of the crafting terminal at `at`.
fn matrix(game: &Game, at: Pos) -> Vec<Option<Item>> {
    let mut cells: Vec<_> = slots(game, at)
        .into_iter()
        .map(|s| s.map(|s| s.item))
        .collect();
    cells.resize(9, None);
    cells
}

fn ghosts(device: &Device, count: usize) -> Vec<Option<Item>> {
    let mut all: Vec<_> = device
        .ghosts
        .iter()
        .map(|g| g.as_ref().map(|s| s.item.clone()))
        .collect();
    all.resize(count, None);
    all
}

fn name(game: &Game, item: &Item) -> String {
    let Some(stack) = game.engine(&item_of(item, 1)) else {
        return item.id.clone();
    };
    let text = game.host.hover_name_text(&stack);
    let text = text.and_then(|text| game.host.text_string(&text));
    text.unwrap_or_else(|_| item.id.clone())
}

impl Window {
    /// Reads the network again when it changed.
    fn read(&mut self, game: &mut Game) {
        let now = if self.what.menu == "chest" {
            // A cell has no count of its changes: read it every time.
            0
        } else {
            net::version(game, self.what.at)
        };
        if now == self.version && now != 0 {
            return;
        }
        self.version = now;
        let mut list = if self.view == 2 {
            Vec::new()
        } else {
            stored(game, &self.what, |access| access.list()).unwrap_or_default()
        };
        if self.view != 1 && self.what.menu != "chest" {
            let made = net::with(game, self.what.at, |_, net| {
                let on = net.on;
                let made = net.patterns.iter().filter(|_| on);
                made.map(|p| p.output.item.clone()).collect::<Vec<_>>()
            });
            for item in made.unwrap_or_default() {
                if !list.iter().any(|s| s.item == item) {
                    list.push(item.many(0));
                }
            }
        }
        let wanted = self.text.to_lowercase();
        let mut named: Vec<(String, Stack)> = list
            .into_iter()
            .map(|s| (name(game, &s.item).to_lowercase(), s))
            .filter(|(name, _)| name.contains(&wanted))
            .collect();
        match self.sort {
            0 => named.sort_by(|a, b| a.0.cmp(&b.0)),
            1 => named.sort_by_key(|(_, s)| std::cmp::Reverse(s.count)),
            _ => {}
        }
        if self.down {
            named.reverse();
        }
        self.list = named.into_iter().map(|(_, s)| s).collect();
        self.scroll = self.scroll.min(self.most_scroll());
    }

    fn most_scroll(&self) -> usize {
        self.list
            .len()
            .div_ceil(9)
            .saturating_sub(layout::rows(self.what.menu))
    }

    fn listed(&self, index: usize) -> Option<&Stack> {
        self.list.get(self.scroll * 9 + index)
    }
}

/// Sends the pictures and numbers of a window, if they changed.
fn show(game: &mut Game, w: &mut Window) {
    let at = w.what.at;
    let menu = w.what.menu;
    if layout::rows(menu) > 0 {
        w.read(game);
    }
    let device = device(game, at);
    let held = game.item_slots(at);
    let mut counts = Vec::new();
    let mut numbers: HashMap<String, String> = HashMap::new();
    let pictures = shown(game, w, &device, &mut numbers);
    let layout = layout(menu);
    let mut items = Vec::new();
    for (index, (role, _)) in layout.slots.iter().enumerate() {
        let mut counted = |stack: &Stack| {
            counts.push(format!("{index}:{}", stack.count));
            game.engine(&item_of(&stack.item, 1))
        };
        items.push(match role {
            Role::Real(slot) => held.get(*slot as usize).cloned().flatten(),
            Role::Ghost(i, _) => {
                let ghost = device.ghosts.get(*i).and_then(Option::as_ref);
                ghost.and_then(|s| game.engine(&item_of(&s.item, s.count)))
            }
            Role::Net(i) => w.listed(*i).and_then(&mut counted),
            Role::Show(i) => pictures.get(*i).and_then(Option::as_ref).and_then(counted),
            Role::Result => {
                let made = craft::recipe(game, &matrix(game, at));
                made.and_then(|(made, _)| game.engine(&item_of(&made.item, made.count)))
            }
        });
    }
    let mut put = |key: &str, value: String| {
        numbers.insert(key.into(), value);
    };
    put("counts", counts.join(","));
    put("scroll", w.scroll.to_string());
    put("most", w.most_scroll().to_string());
    let text = if layout::field(menu).is_some_and(|(_, digits)| digits) {
        w.count.to_string()
    } else {
        w.text.clone()
    };
    put("text", text);
    for (key, value) in [
        ("sort", w.sort),
        ("order", u8::from(w.down)),
        ("view", w.view),
        ("redstone", device.redstone),
        ("mode", device.mode),
        ("full", device.full),
    ] {
        put(key, value.to_string());
    }
    let imports = game.native_block(at) == id("import_bus");
    put("imports", u8::from(imports).to_string());
    let silicon = game.engine(&item_of(&own("silicon"), 1));
    items.push(silicon.map(|mut stack| {
        bridge::set_custom_data(&mut stack, &numbers, None);
        stack
    }));
    if items != w.shown {
        let sent = game.host.menu_set_items(w.player, w.id, items.clone());
        if let Err(error) = sent {
            log::error!("the screen {menu} was not sent: {error:?}");
        }
        w.shown = items;
    }
}

/// The pictures that are no slots, and the texts beside them.
fn shown(
    game: &mut Game,
    w: &mut Window,
    device: &Device,
    numbers: &mut HashMap<String, String>,
) -> Vec<Option<Stack>> {
    let at = w.what.at;
    match w.what.menu {
        "crafting" => vec![w.what.item.as_ref().map(|item| item.many(1))],
        "encoder" => {
            let made = craft::recipe(game, &ghosts(device, 9));
            vec![made.map(|(made, _)| made)]
        }
        "monitor" => {
            let page = &mut w.page;
            let job = net::with(game, at, |_, net| {
                let jobs = net.crafting.jobs();
                *page = (*page).min(jobs.len().saturating_sub(1));
                let job = jobs.get(*page)?;
                Some((job.clone(), net.crafting.job(&job.item)))
            });
            let Some((item, job)) = job.flatten() else {
                return Vec::new();
            };
            let mut all = vec![Some(item)];
            all.extend(job.steps.into_iter().take(27).map(Some));
            all.resize(28, None);
            all.extend(job.missing.into_iter().take(27).map(Some));
            all
        }
        "controller" => {
            let level = net::with(game, at, |_, net| status(net));
            if let Some((message, parts)) = level {
                numbers.insert("message".into(), message);
                numbers.insert("parts".into(), parts);
            }
            Vec::new()
        }
        "chamber" => {
            let pages = net::with(game, at, |_, net| net.providers(at));
            if let Some((page, of)) = pages {
                numbers.insert("page".into(), format!("{} / {of}", page + 1));
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// `TileController#getMsg`, and how many of each block the network has.
fn status(net: &Net) -> (String, String) {
    let message = if net.conflict {
        " - Offline\nController Conflict".into()
    } else if net.on {
        format!(" - Online\nEnergy Used: {} Units / t", net.drain as i64)
    } else {
        let drain = net.drain as i64;
        format!(" - Offline\nPower is low ( {drain} Units / t )")
    };
    let mut parts: HashMap<&str, usize> = HashMap::new();
    for name in net.blocks.values().filter(|name| *name != "controller") {
        *parts.entry(name).or_default() += 1;
    }
    let mut parts: Vec<_> = parts.into_iter().collect();
    parts.sort_by_key(|(name, count)| (std::cmp::Reverse(*count), *name));
    let parts = parts.iter().map(|(name, count)| format!("{name}:{count}"));
    (message, parts.collect::<Vec<_>>().join(","))
}

fn player_slot(player: u128, index: usize) -> Option<ItemPlace> {
    let slot = match index {
        0..27 => index + 9,
        27..36 => index - 27,
        _ => return None,
    };
    let slot = i32::try_from(slot).ok()?;
    Some(ItemPlace::PlayerSlot { player, slot })
}

fn look(game: &mut Game, place: &ItemPlace) -> Option<Stack> {
    let stack = place.stack(&mut *game.host)?;
    Some(stack_of(&game.stack(&stack)))
}

/// Puts another stack where `place` is; false, and nothing changed, when that cannot be.
fn put(game: &mut Game, place: &ItemPlace, new: Option<&Stack>) -> bool {
    let old = place.stack(&mut *game.host);
    let new = match new {
        None => None,
        Some(stack) => match game.engine(&item_of(&stack.item, stack.count)) {
            None => return false,
            some => some,
        },
    };
    let done = game.host.transaction(|host, tx| {
        if let Some(old) = &old
            && place.extract(host, tx, &ItemResource::of(old), old.count()) != old.count()
        {
            return Err(());
        }
        if let Some(new) = &new
            && place.insert(host, tx, &ItemResource::of(new), new.count()) != new.count()
        {
            return Err(());
        }
        Ok(())
    });
    done.is_ok()
}

/// A click with the cursor on a slot that holds at most `limit`: gives the slot and the cursor after it.
fn pickup(
    slot: Option<Stack>,
    held: Option<Stack>,
    right: bool,
    accepts: bool,
    limit: i64,
) -> (Option<Stack>, Option<Stack>) {
    let some = |stack: Stack| Some(stack).filter(|s| s.count > 0);
    match (slot, held) {
        (Some(slot), None) => {
            let take = if right {
                (slot.count + 1) / 2
            } else {
                slot.count
            };
            (
                some(slot.item.many(slot.count - take)),
                some(slot.item.many(take)),
            )
        }
        (None, Some(held)) if accepts => {
            let went = if right { 1 } else { held.count.min(limit) };
            (
                some(held.item.many(went)),
                some(held.item.many(held.count - went)),
            )
        }
        (Some(slot), Some(held)) if slot.item == held.item && accepts => {
            let offered = if right { 1 } else { held.count };
            let went = offered.min(limit - slot.count).max(0);
            (
                some(slot.item.many(slot.count + went)),
                some(held.item.many(held.count - went)),
            )
        }
        (Some(slot), Some(held)) if accepts && !right && held.count <= limit => {
            (Some(held), Some(slot))
        }
        other => other,
    }
}

/// A click in one of our menus.
pub fn clicked(
    host: &mut dyn ServerHost,
    player: u128,
    window: i32,
    slot: i32,
    button: i32,
    mode: i32,
) {
    let Some(menu) = host.menu(player, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(slot) else {
        return;
    };
    if !matches!(mode, PICKUP | QUICK_MOVE) || !matches!(button, 0 | 1) {
        return;
    }
    let (right, quick) = (button == 1, mode == QUICK_MOVE);
    act(host, player, window, |game, w| {
        let cursor = menu.cursor();
        let layout = layout(w.what.menu);
        let click = Click {
            cursor,
            right,
            quick,
        };
        match layout.slots.get(slot) {
            Some((role, _)) => click.on_ours(game, w, *role),
            // The first after ours carries the numbers.
            None if slot > layout.slots.len() => {
                if let Some(place) = player_slot(player, slot - layout.slots.len() - 1) {
                    click.on_inventory(game, w, &place, &layout.slots);
                }
            }
            None => {}
        }
        w.version = 0;
    });
}

struct Click {
    cursor: ItemPlace,
    right: bool,
    quick: bool,
}

/// How many of an item a slot of this block holds.
fn limit(game: &Game, block: &str, item: &Item) -> i64 {
    let most = i64::from(max_stack(game, &item.id));
    match block {
        "pattern_encoder" | "controller" => 1,
        "wireless_access_point" => most.min(16),
        _ => most,
    }
}

/// Whether slot `slot` of `block` takes this item from a player.
fn fits(game: &Game, block: &str, slot: u32, item: &Item) -> bool {
    let craftable = |item: &Item| {
        name_of(&item.id) != Some(craft::ENCODED)
            || craft::read(item).is_some_and(|p| craft::recipe(game, &p.grid).is_some())
    };
    takes(block, slot as usize, name_of(&item.id)) && craftable(item)
}

impl Click {
    fn on_ours(&self, game: &mut Game, w: &mut Window, role: Role) {
        match role {
            Role::Real(slot) => self.on_real(game, w, slot),
            Role::Ghost(i, counted) => self.on_ghost(game, w, i, counted),
            Role::Net(i) => self.on_network(game, w, i),
            Role::Result => self.on_result(game, w),
            Role::Show(i) if w.what.menu == "monitor" && self.quick && !self.right => {
                let shown = w.shown.get(if i == 0 { 0 } else { i });
                let part = shown
                    .and_then(Option::as_ref)
                    .map(|s| stack_of(&game.stack(s)).item);
                let page = w.page;
                if let Some(part) = part {
                    net::with(game, w.what.at, |_, net| {
                        let jobs = net.crafting.jobs();
                        if let Some(job) = jobs.get(page) {
                            net.crafting.cancel(&job.item, &part);
                        }
                    });
                }
            }
            Role::Show(_) => {}
        }
    }

    fn on_real(&self, game: &mut Game, w: &mut Window, slot: u32) {
        let at = w.what.at;
        let block = game.native_block(at);
        let Some(block) = name_of(&block) else { return };
        // The stone keeps what it grinds.
        if block == "quartz_grindstone" && slot == 6 {
            return;
        }
        let before = slots(game, at).into_iter().nth(slot as usize).flatten();
        if self.quick {
            if let Some(stack) = before
                && set_slot(game, at, slot, None)
                && !game.give_whole(&item_of(&stack.item, stack.count))
            {
                set_slot(game, at, slot, Some(&stack));
            }
        } else {
            let held = look(game, &self.cursor);
            let accepts = held
                .as_ref()
                .is_some_and(|held| fits(game, block, slot, &held.item));
            let most = held
                .as_ref()
                .map_or(64, |held| limit(game, block, &held.item));
            let (new, left) = pickup(before.clone(), held.clone(), self.right, accepts, most);
            if new == before || !set_slot(game, at, slot, new.as_ref()) {
                return;
            }
            if !put(game, &self.cursor, left.as_ref()) {
                set_slot(game, at, slot, before.as_ref());
                return;
            }
        }
        changed(game, w, block);
    }

    fn on_ghost(&self, game: &mut Game, w: &Window, index: usize, counted: bool) {
        let held = look(game, &self.cursor);
        devices::set(game, w.what.at, |device| {
            if device.ghosts.len() <= index {
                device.ghosts.resize(index + 1, None);
            }
            let ghost = &mut device.ghosts[index];
            *ghost = match held {
                Some(held) if counted && !self.right => Some(held),
                Some(held) => Some(held.item.many(1)),
                None if self.right => ghost
                    .take()
                    .map(|s| s.item.many(s.count - 1))
                    .filter(|s| s.count > 0),
                None => None,
            };
        });
        net::changed(game.level.dimension_id(), w.what.at);
    }

    /// `AppEngContainer#a` for a slot of the network.
    fn on_network(&self, game: &mut Game, w: &mut Window, index: usize) {
        let held = look(game, &self.cursor);
        let listed = w.listed(index).cloned();
        if let Some(held) = held {
            let offered = if self.right { 1 } else { held.count };
            if self.quick {
                return;
            }
            let went = stored(game, &w.what, |access| access.add(&held.item, offered));
            if let Some(went @ 1..) = went {
                let left = Some(held.item.many(held.count - went)).filter(|s| s.count > 0);
                put(game, &self.cursor, left.as_ref());
            }
            return;
        }
        let Some(listed) = listed else { return };
        if listed.count == 0 {
            let what = Opening {
                menu: "crafting",
                item: Some(listed.item),
                back: w.what.menu,
                ..w.what.clone()
            };
            follow(game, w.player, what);
            return;
        }
        let most = i64::from(max_stack(game, &listed.item.id));
        let wanted = match (self.quick, self.right) {
            (true, false) => most.min(64),
            (true, true) => 1,
            (false, false) => most,
            (false, true) => (listed.count.min(most) + 1) / 2,
        };
        let got = stored(game, &w.what, |access| access.extract(&listed.item, wanted));
        let Some(got @ 1..) = got else { return };
        let given = if self.quick && !self.right {
            game.give_whole(&item_of(&listed.item, got))
        } else {
            put(game, &self.cursor, Some(&listed.item.many(got)))
        };
        if !given {
            stored(game, &w.what, |access| access.insert(&listed.item, got));
        }
    }

    /// `SlotCraftingTerminal#doClick`.
    fn on_result(&self, game: &mut Game, w: &Window) {
        let at = w.what.at;
        let Some((made, _)) = craft::recipe(game, &matrix(game, at)) else {
            return;
        };
        let most = i64::from(max_stack(game, &made.item.id));
        let times = if self.quick || self.right {
            (most / made.count.max(1)).max(1)
        } else {
            1
        };
        for _ in 0..times {
            let held = look(game, &self.cursor);
            let there = match &held {
                _ if self.quick => 0,
                None => 0,
                Some(held) if held.item == made.item => held.count,
                Some(_) => return,
            };
            if there + made.count > most {
                return;
            }
            let grid = matrix(game, at);
            let cells: Vec<_> = grid
                .iter()
                .map(|cell| Some(item_of(cell.as_ref()?, 1)))
                .collect();
            let Some((now, kept)) = game.craft(&cells) else {
                return;
            };
            if stack_of(&now) != made {
                return;
            }
            let given = if self.quick {
                game.give_whole(&now)
            } else {
                put(
                    game,
                    &self.cursor,
                    Some(&made.item.many(there + made.count)),
                )
            };
            if !given {
                return;
            }
            refill(game, w, &grid, &made.item, &kept);
        }
    }

    fn on_inventory(
        &self,
        game: &mut Game,
        w: &mut Window,
        place: &ItemPlace,
        ours: &[(Role, [f32; 2])],
    ) {
        let there = look(game, place);
        if !self.quick {
            let held = look(game, &self.cursor);
            let most = held
                .as_ref()
                .map_or(64, |held| i64::from(max_stack(game, &held.item.id)));
            let (new, left) = pickup(there.clone(), held, self.right, true, most);
            if new != there
                && put(game, place, new.as_ref())
                && !put(game, &self.cursor, left.as_ref())
            {
                put(game, place, there.as_ref());
            }
            return;
        }
        let Some(mut moving) = there else { return };
        let before = moving.count;
        let at = w.what.at;
        let block = game.native_block(at);
        let Some(block) = name_of(&block) else { return };
        for role in ours.iter().map(|(role, _)| *role) {
            let Role::Real(slot) = role else { continue };
            // The grid is filled by hand; shift goes to the network.
            if moving.count == 0 || block == "crafting_terminal" {
                break;
            }
            if !fits(game, block, slot, &moving.item) {
                continue;
            }
            let now = slots(game, at).into_iter().nth(slot as usize).flatten();
            let has = match &now {
                Some(now) if now.item != moving.item => continue,
                Some(now) => now.count,
                None => 0,
            };
            let went = (limit(game, block, &moving.item) - has).clamp(0, moving.count);
            if went > 0 && set_slot(game, at, slot, Some(&moving.item.many(has + went))) {
                moving.count -= went;
            }
        }
        if layout::rows(w.what.menu) > 0 && moving.count > 0 {
            let went = stored(game, &w.what, |access| {
                access.add(&moving.item, moving.count)
            });
            moving.count -= went.unwrap_or(0);
        }
        if moving.count != before {
            put(game, place, Some(&moving).filter(|s| s.count > 0));
            changed(game, w, block);
        }
    }
}

/// After a craft: each cell of the grid is filled again from the network, or loses one.
fn refill(
    game: &mut Game,
    w: &Window,
    grid: &[Option<Item>],
    output: &Item,
    kept: &[Option<rekkit_hooks::Stack>],
) {
    let at = w.what.at;
    let held = slots(game, at);
    for (cell, item) in grid.iter().enumerate() {
        let (Some(item), Some(Some(now))) = (item, held.get(cell)) else {
            continue;
        };
        let keeps = kept.get(cell).and_then(Option::as_ref).map(stack_of);
        let new = if let Some(kept) = keeps {
            Some(kept)
        } else {
            let again = stored(game, &w.what, |access| {
                if !access.power.has(1.0) {
                    return None;
                }
                let found = if access.extract(item, 1) == 1 {
                    Some(item.clone())
                } else {
                    let listed = access.list();
                    let other = craft::substitute(access, grid, cell, output, &listed);
                    other.filter(|other| access.extract(other, 1) == 1)
                };
                if found.is_some() {
                    access.power.take(1.0);
                }
                found
            });
            match again.flatten() {
                Some(again) if again == *item => continue,
                Some(again) if now.count == 1 => Some(again.many(1)),
                Some(again) => {
                    stored(game, &w.what, |access| access.insert(&again, 1));
                    Some(item.many(now.count - 1))
                }
                None => Some(item.many(now.count - 1)).filter(|s| s.count > 0),
            }
        };
        set_slot(game, at, cell as u32, new.as_ref());
    }
}

/// What the block does when a player changed its slots.
fn changed(game: &mut Game, w: &mut Window, block: &str) {
    let at = w.what.at;
    net::changed(game.level.dimension_id(), at);
    let held = game.item_slots(at);
    let first = held.first().cloned().flatten();
    match block {
        "controller" => {
            let done = held.get(1).is_some_and(Option::is_some);
            if let Some(mut terminal) = first.filter(|_| !done) {
                let [x, y, z] = at;
                let data = HashMap::from([
                    ("key".to_string(), key(game, at).to_string()),
                    ("at".to_string(), format!("{x} {y} {z}")),
                    ("level".to_string(), game.level.dimension_id().to_string()),
                ]);
                bridge::set_custom_data(&mut terminal, &data, None);
                game.set_item_slot(at, 0, None);
                game.set_item_slot(at, 1, Some(terminal));
            }
        }
        "preformatter" => {
            let cell = first.and_then(|s| read_cell(&game.item_id(s.item()), &s));
            if let Some(cell) = cell {
                w.text = cell.name.clone();
                devices::set(game, at, |device| {
                    device.name = cell.name;
                    if !cell.filter.is_empty() {
                        device.ghosts = cell.filter.iter().map(|f| Some(f.many(1))).collect();
                    }
                });
            }
        }
        "pattern_encoder" => {
            let pattern = first.and_then(|s| craft::read(&stack_of(&game.stack(&s)).item));
            if let Some(pattern) = pattern {
                devices::set(game, at, |device| {
                    let cells = pattern.grid.iter();
                    device.ghosts = cells.map(|c| Some(c.as_ref()?.many(1))).collect();
                });
            }
        }
        _ => {}
    }
}

/// The controller's key; a new one gets the time it was asked for.
pub fn key(game: &mut Game, at: Pos) -> i64 {
    let now = game.game_time().max(1);
    let key = game.native_with_mod_block_entity(at, |e| {
        machine::get::<i64>(&e.nbt, KEY).unwrap_or_else(|| {
            machine::put(&mut e.nbt, KEY, &now);
            now
        })
    });
    key.unwrap_or(0)
}

/// A button, or a typed character.
pub fn button(host: &mut dyn ServerHost, player: u128, button: i32) {
    let window = windows(|all| all.iter().find(|w| w.player == player).map(|w| w.id));
    let Some(window) = window else { return };
    act(host, player, window, |game, w| {
        w.version = 0;
        if button >= TYPED {
            if let Some(c) = u32::try_from(button - TYPED).ok().and_then(char::from_u32) {
                typed(game, w, c);
            }
        } else if button >= SCROLL {
            w.scroll = usize::try_from(button - SCROLL)
                .unwrap_or(0)
                .min(w.most_scroll());
        } else {
            pressed(game, w, button);
        }
    });
}

fn typed(game: &mut Game, w: &mut Window, c: char) {
    let Some((_, digits)) = layout::field(w.what.menu) else {
        return;
    };
    if digits {
        let count = match c {
            BACKSPACE => w.count / 10,
            c => match c.to_digit(10) {
                Some(digit) => w.count.saturating_mul(10).saturating_add(i64::from(digit)),
                None => return,
            },
        };
        count_to(game, w, count);
    } else if c == BACKSPACE {
        w.text.pop();
    } else if !c.is_control() && w.text.chars().count() < TEXT {
        w.text.push(c);
    }
    if !digits {
        w.scroll = 0;
    }
}

/// Sets the number of a screen, within what it takes.
fn count_to(game: &mut Game, w: &mut Window, count: i64) {
    let at = w.what.at;
    let most = if w.what.menu == "emitter" {
        1 << 30
    } else {
        4096
    };
    w.count = count.clamp(1, most);
    let count = w.count;
    match w.what.menu {
        "emitter" => devices::set(game, at, |d| d.limit = count),
        PRIORITY => devices::set(game, at, |d| d.priority = count as i32),
        _ => return,
    }
    net::changed(game.level.dimension_id(), at);
}

fn pressed(game: &mut Game, w: &mut Window, button: i32) {
    let at = w.what.at;
    let block = game.native_block(at);
    let block = name_of(&block).unwrap_or("");
    let cycle = |n: &mut u8, of: u8| *n = (*n + 1) % of;
    match button {
        ADD..BEGIN if layout::field(w.what.menu).is_some_and(|(_, digits)| digits) => {
            let step = STEPS[(button - ADD) as usize];
            // From one, plus ten makes ten.
            let count = if w.count == 1 && step > 1 {
                step
            } else {
                w.count + step
            };
            count_to(game, w, count);
        }
        BEGIN => begin(game, w),
        REDSTONE | MODE | FULL => {
            devices::set(game, at, |d| match button {
                REDSTONE if block == "level_emitter" => d.redstone = u8::from(d.redstone != 1),
                REDSTONE => cycle(&mut d.redstone, if block == "io_port" { 3 } else { 4 }),
                MODE => cycle(&mut d.mode, if block == "export_bus" { 4 } else { 2 }),
                _ => cycle(&mut d.full, 3),
            });
            net::changed(game.level.dimension_id(), at);
        }
        SORT => cycle(&mut w.sort, 3),
        ORDER => w.down = !w.down,
        VIEW => cycle(&mut w.view, 3),
        NEXT | PREVIOUS if w.what.menu == "monitor" => {
            let jobs = net::with(game, at, |_, net| net.crafting.jobs().len()).unwrap_or(0);
            w.page = turned(w.page, jobs, button == NEXT);
        }
        NEXT | PREVIOUS if w.what.menu == "chamber" => {
            let next = net::with(game, at, |_, net| net.provider_after(at, button == NEXT));
            if let Some(next) = next.flatten() {
                w.what.at = next;
            }
        }
        _ => {}
    }
}

/// The page after or before `page` of `of`, round and round.
pub fn turned(page: usize, of: usize, next: bool) -> usize {
    match of {
        0 => 0,
        of if next => (page + 1) % of,
        of => (page + of - 1) % of,
    }
}

/// The screen's one big button.
fn begin(game: &mut Game, w: &mut Window) {
    let at = w.what.at;
    match w.what.menu {
        "crafting" => {
            if let Some(item) = w.what.item.take() {
                let order = item.many(w.count);
                net::with(game, at, |_, net| net.crafting.order(&order, None));
            }
            let back = Opening {
                menu: w.what.back,
                item: None,
                ..w.what.clone()
            };
            follow(game, w.player, back);
        }
        "encoder" => {
            let grid = ghosts(&device(game, at), 9);
            let blank = slots(game, at).into_iter().next().flatten();
            let made = craft::recipe(game, &grid);
            if let (Some(_), Some((output, _)), Ok(grid)) = (blank, made, grid.try_into())
                && let Some(pattern) = craft::write(game, &Encoded { grid, output })
            {
                set_slot(game, at, 0, Some(&pattern));
            }
        }
        "preformatter" => {
            let first = game.item_slot(at, 0);
            let cell = first.and_then(|s| Some((read_cell(&game.item_id(s.item()), &s)?, s)));
            let Some((mut cell, stack)) = cell else {
                w.text.clear();
                devices::set(game, at, |d| {
                    d.ghosts.clear();
                    d.name.clear();
                });
                return;
            };
            let mut filter: Vec<Item> = Vec::new();
            for item in ghosts(&device(game, at), 54).into_iter().flatten() {
                if !filter
                    .iter()
                    .any(|f| super::stores::World(game).same_type(f, &item))
                {
                    filter.push(item);
                }
            }
            cell.filter = filter;
            cell.name = w.text.clone();
            let name = w.text.clone();
            devices::set(game, at, |d| d.name = name);
            if let Some(stack) = write_cell(&cell, &stack) {
                game.set_item_slot(at, 0, Some(stack));
            }
        }
        _ => {}
    }
}

/// The menus of the mod, by the part that draws them.
pub fn menus() -> impl Iterator<Item = &'static str> {
    MENUS.into_iter().chain([PRIORITY])
}
