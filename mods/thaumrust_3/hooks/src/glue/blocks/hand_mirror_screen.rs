//! The hand mirror's screen in the game (`tc::hand_mirror_screen`). The item's use calls [`open`].
//!
//! The slot is not the held mirror's own (`MenuSlotPlace::HeldItem`): the engine would lock the mirror, which may
//! be put in its own screen. It is a mod place, one for each open screen, that always shows a plain hand mirror;
//! the `ITEM_ITEMS` handler of that place is the slot. The engine does not put it back when a transaction aborts,
//! so nothing may refuse a stack after the click took another out: see [`Input::insert`].

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_hooks::bridge;
use tc::hand_mirror_screen::{self as rules, HandMirror, Step};
use tc::magic_mirror::Place;
use tc::magic_mirror::transport::Sent;

use super::magic_mirror_transport::{break_link, send_by_hand};

const PROVIDER: &str = "thaumrust_3:hand_mirror_screen";

struct Open {
    key: u64,
    player: u128,
    window: i32,
    screen: HandMirror<ItemStack>,
    /// A click swaps the slot's stack for the hand mirror on the cursor.
    swapping: bool,
    /// Where the player was last, for the stack of one who is gone.
    last: Option<(LevelRef, [f64; 3])>,
    /// Ticks for which the part of the level that has this place did not have the player.
    missing: u32,
}

static OPEN: Mutex<Vec<Open>> = Mutex::new(Vec::new());
/// How long a player may be in no part of the level before their stack is thrown out.
const GONE_TICKS: u32 = 20;

static NEXT: AtomicU64 = AtomicU64::new(1);

/// No call into the engine while this is held: it may come back to the slot or to [`closed`].
fn open_menus() -> MutexGuard<'static, Vec<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn with<R>(key: u64, f: impl FnOnce(&mut Open) -> R) -> Option<R> {
    open_menus().iter_mut().find(|open| open.key == key).map(f)
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(rules::MENU, MirrorMenu);
    r.place_provider(PROVIDER, Arc::new(Carrier));
    r.item_capability(&ITEM_ITEMS, rules::ITEM, |_, place| match place {
        ItemPlace::Mod { provider, key } if *provider == PROVIDER => {
            let slot: Box<dyn ResourceHandler<ItemResource>> = Box::new(Input(*key));
            Some(slot)
        }
        _ => None,
    });
}

/// The stack the engine asks for the slot. It never changes and nobody can take it.
struct Carrier;

impl PlaceProvider for Carrier {
    fn stack(&self, host: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        with(key, |_| ())?;
        ItemStack::new(host.item_key(&Identifier::parse(rules::ITEM).ok()?)?, 1)
    }

    fn insert(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: u64,
        _: &ItemResource,
        _: u32,
    ) -> u32 {
        0
    }

    fn extract(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: u64,
        _: &ItemResource,
        _: u32,
    ) -> u32 {
        0
    }
}

/// The slot of the screen with this key.
struct Input(u64);

impl Input {
    fn held(&self) -> Option<ItemStack> {
        with(self.0, |open| open.screen.input.clone())?
    }

    /// Whether the player has a hand mirror on the cursor.
    fn mirror_on_cursor(&self, host: &mut dyn ServerHost) -> bool {
        let Some((player, window)) = with(self.0, |open| (open.player, open.window)) else {
            return false;
        };
        let Some(menu) = host.menu(player, window) else {
            return false;
        };
        let carried = menu.cursor().stack(host);
        carried.is_some_and(|stack| stack.item().id(&*host) == rules::ITEM)
    }
}

/// Whether the slot takes no such stack: a hand mirror goes in only by a click (`ContainerHandMirror#b:56`).
fn refused(mirror: bool, swapping: bool, on_cursor: impl FnOnce() -> bool) -> bool {
    mirror && !swapping && !on_cursor()
}

impl ResourceHandler<ItemResource> for Input {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, _: &mut dyn ServerHost, _: usize) -> Option<ItemResource> {
        self.held().map(|stack| ItemResource::of(&stack))
    }

    fn amount(&self, _: &mut dyn ServerHost, _: usize) -> u32 {
        self.held().map_or(0, |stack| stack.count())
    }

    fn capacity(&self, host: &mut dyn ServerHost, _: usize, resource: &ItemResource) -> u32 {
        host.max_stack_size(resource.item()).unwrap_or(64)
    }

    /// A shift-click never puts a hand mirror in, a click does. A click has it on the cursor, or took it from
    /// there just now to swap it: refusing that would lose the stack that was in the slot.
    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let swapping = with(self.0, |open| std::mem::take(&mut open.swapping)) == Some(true);
        let mirror = resource.item().id(&*host) == rules::ITEM;
        if index != 0 || refused(mirror, swapping, || self.mirror_on_cursor(host)) {
            return 0;
        }
        let held = self.held();
        let other = |held: &ItemStack| ItemResource::of(held) != *resource;
        if held.as_ref().is_some_and(other) {
            return 0;
        }
        let held = held.map_or(0, |held| held.count());
        let put = rules::fitting(held, self.capacity(host, index, resource), amount);
        if put == 0 {
            return 0;
        }
        let Some(stack) = resource.to_stack(held + put) else {
            return 0;
        };
        with(self.0, |open| open.screen.input = Some(stack)).map_or(0, |()| put)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some(held) = self.held().filter(|_| index == 0) else {
            return 0;
        };
        if ItemResource::of(&held) != *resource {
            return 0;
        }
        let taken = amount.min(held.count());
        let left = held.count() - taken;
        let stack = resource.to_stack(left);
        if left > 0 && stack.is_none() {
            return 0;
        }
        let swapping = left == 0 && self.mirror_on_cursor(host);
        let done = with(self.0, |open| {
            open.screen.input = stack.filter(|_| left > 0);
            open.swapping = swapping;
        });
        done.map_or(0, |()| taken)
    }
}

/// Opens the screen of `mirror`, which `player` holds. On the server; the caller has checked the link.
pub fn open(host: &mut dyn ServerHost, player: PlayerRef, mirror: &ItemStack) -> bool {
    let mut keys = host.menu_keys().into_iter();
    let Some(menu) = keys.find(|menu| menu.id(&*host) == rules::MENU) else {
        log::error!("no menu {}", rules::MENU);
        return false;
    };
    let title = Text::literal("");
    let opened = player.open_mod_menu(host, menu, title, Vec::new(), None, MenuReplace::CloseFirst);
    let window = match opened {
        Ok(Some(window)) => window,
        Ok(None) => return false,
        Err(error) => {
            log::warn!("a hand mirror's screen did not open: {error:?}");
            return false;
        }
    };
    let key = NEXT.fetch_add(1, Ordering::Relaxed);
    open_menus().push(Open {
        key,
        player: player.uuid(),
        window,
        screen: HandMirror::new(mirror.clone()),
        swapping: false,
        last: None,
        missing: 0,
    });
    if !show(host, player, window, key) {
        host.close_menu(player.uuid());
        open_menus().retain(|open| open.key != key);
        return false;
    }
    true
}

/// Ties the menu's slot to ours. Again after we changed it: only then does the player see it.
fn show(host: &mut dyn ServerHost, player: PlayerRef, window: i32, key: u64) -> bool {
    let slot = MenuSlotPlace::ModItem {
        provider: PROVIDER,
        key,
        slot: 0,
    };
    let shown = player.back_mod_menu_slots(host, window, vec![slot]);
    if let Err(refusal) = &shown {
        log::warn!("a hand mirror's screen has no slot: {refusal:?}");
    }
    shown.is_ok()
}

/// `menu_closed`: what could not go comes back.
pub fn closed(host: &mut dyn ServerHost, event: &MenuClosedEvent) {
    take_out(host, |open| {
        open.player == event.uuid && open.window == event.window
    });
}

/// Forgets an open screen and gives its stack back.
fn take_out(host: &mut dyn ServerHost, which: impl Fn(&Open) -> bool) {
    let open = {
        let mut open = open_menus();
        let Some(at) = open.iter().position(which) else {
            return;
        };
        open.remove(at)
    };
    give_back(host, open);
}

/// Throws the slot's stack in front of the player, as the original does, or where a player was who is gone.
fn give_back(host: &mut dyn ServerHost, open: Open) {
    let Some(mut stack) = open.screen.input else {
        return;
    };
    if let Some(player) = host.player(open.player) {
        match player.drop_stack(host, stack.clone(), false) {
            Ok(None) => return,
            Ok(Some(left)) => stack = left,
            Err(error) => log::warn!("a hand mirror's stack was not thrown: {error:?}"),
        }
    }
    let Some((level, at)) = open.last else {
        log::error!("a hand mirror's stack is lost: its player is gone");
        return;
    };
    let pos = at.map(|at| at.floor() as i32);
    if let Err(error) = level.pop_resource(host, pos, stack) {
        log::error!("a hand mirror's stack is lost at {pos:?}: {error:?}");
    }
}

/// `level_tick_post` on the server: sends what was put in by the players of this level.
pub fn tick(host: &mut dyn ServerHost) {
    let open: Vec<_> = open_menus()
        .iter()
        .map(|open| (open.key, open.player, open.window))
        .collect();
    if open.is_empty() {
        return;
    }
    let here = host.level(host.dimension());
    for (key, uuid, window) in open {
        let Some(player) = host.player(uuid) else {
            // Another part of the level may have the player, who may also be on the way to it.
            let last = with(key, |open| open.last).flatten();
            if last.is_some_and(|last| super::held::holds(host, last)) {
                let missing = with(key, |open| {
                    open.missing += 1;
                    open.missing
                });
                if missing > Some(GONE_TICKS) {
                    take_out(host, |open| open.key == key);
                }
            }
            continue;
        };
        let level = player.entity().level(&*host);
        if level.is_none() || level != here {
            continue;
        }
        let last = level.zip(player.entity().position(&*host));
        let step = with(key, |open| {
            open.last = last.or(open.last);
            open.missing = 0;
            open.swapping = false;
            open.screen.step()
        });
        match step {
            None | Some(Step::Nothing) => {}
            Some(Step::Close) => host.close_menu(uuid),
            Some(Step::Send(items)) => send(host, player, window, key, &items),
        }
    }
}

fn send(host: &mut dyn ServerHost, player: PlayerRef, window: i32, key: u64, items: &ItemStack) {
    let Some(old) = with(key, |open| open.screen.mirror.clone()) else {
        return;
    };
    let mut mirror = old.clone();
    match send_by_hand(host, player, &mut mirror, items) {
        Sent::Kept => {}
        Sent::Gone => {
            if with(key, |open| open.screen.gone(items)) == Some(true) {
                show(host, player, window, key);
            }
        }
        Sent::Broken => {
            with(key, |open| open.screen.mirror = mirror.clone());
            write_back(host, player, &old, mirror);
        }
    }
}

/// Whether `stack` is a hand mirror linked to `link`.
pub fn is_linked(host: &dyn Host, stack: &ItemStack, link: &Place) -> bool {
    stack.item().id(host) == rules::ITEM
        && Place::from_item(&bridge::custom_data(stack)).as_ref() == Some(link)
}

/// There is no mirror at `link`: the player's hand mirror forgets it, the one of the open screen first.
pub fn forget_link(host: &mut dyn ServerHost, player: PlayerRef, link: &Place) {
    let uuid = player.uuid();
    let screens: Vec<_> = open_menus()
        .iter()
        .filter(|open| open.player == uuid)
        .map(|open| (open.key, open.screen.mirror.clone()))
        .collect();
    let mut screens = screens.into_iter();
    let screen = screens.find(|(_, mirror)| is_linked(&*host, mirror, link));
    let (key, old) = if let Some((key, mirror)) = screen {
        (Some(key), mirror)
    } else {
        let carried = slots().find_map(|(slot, _)| {
            let place = ItemPlace::PlayerSlot { player: uuid, slot };
            let stack = place.stack(host)?;
            is_linked(&*host, &stack, link).then_some(stack)
        });
        let Some(mirror) = carried else {
            return;
        };
        (None, mirror)
    };
    let mut mirror = old.clone();
    break_link(host, player, &mut mirror);
    if let Some(key) = key {
        with(key, |open| open.screen.mirror = mirror.clone());
    }
    write_back(host, player, &old, mirror);
}

/// A player's slots, each with its numbers for reading and for writing: the offhand has two.
fn slots() -> impl Iterator<Item = (i32, u32)> {
    let slots = (0_i32..36).map(|slot| (slot, slot.cast_unsigned()));
    slots.chain([(-106, 40)])
}

/// The mirror lost its link: the player's own one too, wherever it was put since the screen opened.
fn write_back(host: &mut dyn ServerHost, player: PlayerRef, old: &ItemStack, new: ItemStack) {
    for (read, write) in slots() {
        let place = ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: read,
        };
        if place.stack(host).as_ref() == Some(old) {
            if let Err(refusal) = player.set_inventory_slot(host, write, Some(new)) {
                log::error!("a hand mirror keeps its broken link: {refusal:?}");
            }
            return;
        }
    }
}

/// `server_stopped`.
pub fn stopped() {
    open_menus().clear();
}

struct MirrorMenu;

#[mod_api::horizon_part]
impl MenuPart for MirrorMenu {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: rules::SIZE[0],
            height: rules::SIZE[1],
            slots: vec![Some(rules::SLOT)],
            inventory_x: rules::INVENTORY[0],
            inventory_y: rules::INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let [x, y] = event.origin;
        let [w, h] = rules::SIZE;
        let panel = [0.0, 0.0, w, h];
        event.draw.sprite(rules::SHEET, panel, [x, y, w, h], None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::__private::{ModPhase, PhaseOwner};
    use mod_api::testing::{FakeHost, with_mods};

    const COBBLE: &str = "minecraft:cobblestone";
    const DIRT: &str = "minecraft:dirt";
    const KEY: u64 = u64::MAX;

    #[test]
    fn only_a_click_puts_a_hand_mirror_in() {
        assert!(refused(true, false, || false), "a shift-click");
        assert!(!refused(true, false, || true));
        assert!(!refused(true, true, || false), "swapped just now");
        assert!(!refused(false, false, || false));
    }

    #[test]
    fn a_shift_click_fills_the_slot_up_to_a_full_stack() {
        with_mods(Vec::new().into(), || {
            let mut fake = FakeHost::new();
            let ids = [rules::ITEM, COBBLE, DIRT].map(|id| Identifier::parse(id).unwrap());
            fake.registries.resolve_items(ids.clone()).unwrap();
            let _world = PhaseOwner::scope(ModPhase::World);
            let host: &mut dyn ServerHost = &mut fake;
            let [mirror, cobble, dirt] =
                ids.map(|id| ItemStack::new(host.item_key(&id).unwrap(), 1).unwrap());
            open_menus().push(Open {
                key: KEY,
                player: 1,
                window: 1,
                screen: HandMirror::new(mirror),
                swapping: false,
                last: None,
                missing: 0,
            });
            let slot = Input(KEY);
            let put = |host: &mut dyn ServerHost, stack: &ItemStack, n| {
                let item = ItemResource::of(stack);
                host.transaction(|host, tx| Ok::<_, ()>(slot.insert(host, tx, 0, &item, n)))
                    .unwrap()
            };
            assert_eq!(put(host, &cobble, 40), 40);
            assert_eq!(put(host, &dirt, 5), 0, "another item is in the slot");
            assert_eq!(put(host, &cobble, 40), 24, "up to a full stack");
            assert_eq!(put(host, &cobble, 40), 0);
            // Back to the player, who has room for 60.
            let item = ItemResource::of(&cobble);
            let taken =
                host.transaction(|host, tx| Ok::<_, ()>(slot.extract(host, tx, 0, &item, 60)));
            assert_eq!(taken, Ok(60));
            assert_eq!(slot.amount(host, 0), 4);
            open_menus().retain(|open| open.key != KEY);
        });
    }
}
