//! Backpacks (`ItemBackpack`, `ContainerBackpack`, `PickupHandlerStorage`, `ResupplyHandler`): their
//! contents are the stack's own item container, their mode its custom data.

use fo::backpacks::{self, Mode};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge::{custom_data, remove_custom_data, set_custom_data};
use rekkit_hooks::page::Page;
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

const BAGS: [&str; 14] = [
    "forestry:miner_bag",
    "forestry:miner_bag_t2",
    "forestry:digger_bag",
    "forestry:digger_bag_t2",
    "forestry:forester_bag",
    "forestry:forester_bag_t2",
    "forestry:hunter_bag",
    "forestry:hunter_bag_t2",
    "forestry:adventurer_bag",
    "forestry:adventurer_bag_t2",
    "forestry:builder_bag",
    "forestry:builder_bag_t2",
    "forestry:apiarist_bag",
    "forestry:lepidopterist_bag",
];
/// Where a hidden page's slots go.
const AWAY: f32 = -9999.0;
const PAGES: u8 = 5;
const LEFT: [f32; 4] = [99.0, 7.0, 12.0, 12.0];
const RIGHT: [f32; 4] = [180.0, 7.0, 12.0, 12.0];
/// Ticks after the switch before a pack resupplies.
const DELAY: i64 = 37;

#[derive(Clone, Copy)]
struct Open {
    window: i32,
    hand: Hand,
    page: u8,
}

/// The backpack screen each player last opened.
static OPEN: Mutex<BTreeMap<u128, Open>> = Mutex::new(BTreeMap::new());

pub fn register(r: &mut dyn Registrar) {
    for id in BAGS {
        let Some(slots) = backpacks::slots(id) else {
            continue;
        };
        let key = r.item_key(id);
        r.item_container(&key, move |_: &dyn Host| Some(slots as u32));
        r.item_part(key, Bag(id));
        r.menu_part(id, Bag(id));
    }
}

fn last(player: u128) -> Option<Open> {
    OPEN.lock().ok()?.get(&player).copied()
}

fn is_open(host: &mut dyn ServerHost, player: u128) -> bool {
    last(player).is_some_and(|open| {
        let menu = host.menu(player, open.window);
        menu.and_then(|menu| menu.kind(host).flatten())
            .is_some_and(|kind| backpacks::kind(&kind).is_some())
    })
}

fn open(
    host: &mut dyn ServerHost,
    player: u128,
    id: &str,
    hand: Hand,
    page: u8,
    replace: MenuReplace,
) -> Option<()> {
    let found = host.player(player)?;
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == id)?;
    let title = Text::translate(format!("item.{}", id.replace(':', ".")), Vec::new());
    let window = found.open_mod_menu(host, menu, title, vec![page], None, replace);
    let window = window.ok().flatten()?;
    let slots = 0..backpacks::slots(id)?;
    let places = slots.map(|slot| MenuSlotPlace::HeldItem { hand, slot });
    if let Err(error) = found.back_mod_menu_slots(host, window, places.collect()) {
        log::error!("{id} did not open: {error:?}");
        host.close_menu(player);
        return None;
    }
    OPEN.lock()
        .ok()?
        .insert(player, Open { window, hand, page });
    Some(())
}

fn mode_of(stack: &ItemStack) -> Mode {
    Mode::of(custom_data(stack).get("mode").map(String::as_str))
}

fn takes(host: &dyn Host, bag: &str, item: ItemKey) -> bool {
    let tags = host.tags();
    backpacks::accepts(bag, &item.id(host), &|tag| {
        let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
        key.and_then(|key| tags.is_in_tag(item, key)) == Some(true)
    })
}

/// `switchMode`, on the stack in `hand`.
fn switch(host: &mut dyn ServerHost, player: u128, hand: Hand, stack: &ItemStack) {
    let next = mode_of(stack).next();
    let mut new = stack.clone();
    match next.name() {
        Some(name) => {
            let mut data = HashMap::from([("mode".to_string(), name.to_string())]);
            if next == Mode::Resupply
                && let Some(game) = Game::new(host)
            {
                let now = game.with_player(player, None).game_time();
                data.insert("since".into(), now.to_string());
            }
            set_custom_data(&mut new, &data, None);
        }
        None => {
            remove_custom_data(&mut new, "mode");
            remove_custom_data(&mut new, "since");
        }
    }
    let place = ItemPlace::PlayerHand { player, hand };
    let done: Result<(), ()> = host.transaction(|host, tx| {
        let was = ItemResource::of(stack);
        if place.extract(host, tx, &was, stack.count()) != stack.count()
            || place.insert(host, tx, &ItemResource::of(&new), new.count()) != new.count()
        {
            return Err(());
        }
        Ok(())
    });
    if done.is_err() {
        log::error!("the mode of a backpack was not changed");
    }
}

/// `moveItemStack`: matching stacks first, then empty slots. How many went in.
fn move_into(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    into: &Capability<dyn ResourceHandler<ItemResource>>,
    resource: &ItemResource,
    count: u32,
) -> u32 {
    let mut left = count;
    let size = into.size(host);
    for empty in [false, true] {
        for at in 0..size {
            if left > 0 && (into.amount(host, at) == 0) == empty {
                left -= into.insert(host, tx, at, resource, left).min(left);
            }
        }
    }
    count - left
}

/// `topOffPlayerInventory`: into the player's partly filled stacks of the same item.
fn top_off(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    player: u128,
    resource: &ItemResource,
    count: u32,
) -> u32 {
    let mut left = count;
    for slot in 0..36 {
        let place = ItemPlace::PlayerSlot { player, slot };
        let there = place.stack(&mut *host);
        if left > 0 && there.is_some_and(|there| ItemResource::of(&there) == *resource) {
            left -= place.insert(host, tx, resource, left).min(left);
        }
    }
    count - left
}

/// `PickupHandlerStorage.onItemPickup` (`Hooks::item_picked_up`).
pub fn picked_up(host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
    // Asked at every touch, also while the item cannot be taken yet.
    if event.item.pickup_delay(host) != Some(0) {
        return;
    }
    let Some(lying) = event.item.stack(host) else {
        return;
    };
    let player = event.player;
    if is_open(host, player) {
        return;
    }
    let mut bags = Vec::new();
    for slot in (0..36).chain([40]) {
        let place = ItemPlace::PlayerSlot { player, slot };
        let Some(bag) = place.stack(&mut *host) else {
            continue;
        };
        let id = bag.item().id(host);
        if takes(host, &id, lying.item())
            && mode_of(&bag) != Mode::Locked
            && let Some(inside) = place.capability(host, &ITEM_ITEMS)
        {
            bags.push(inside);
        }
    }
    if bags.is_empty() {
        return;
    }
    let resource = ItemResource::of(&lying);
    let count = lying.count();
    let done: Result<u32, ()> = host.transaction(|host, tx| {
        let topped = top_off(host, tx, player, &resource, count);
        let mut left = count - topped;
        for bag in &bags {
            left -= move_into(host, tx, bag, &resource, left);
        }
        // Nothing for a bag: vanilla's own pickup does the rest.
        if left == count - topped {
            Err(())
        } else {
            Ok(left)
        }
    });
    let Ok(left) = done else {
        return;
    };
    if left == 0 {
        event.item.entity().discard(host);
        *event.can_pickup = TriState::False;
    } else if let Some(rest) = resource.to_stack(left)
        && let Err(error) = event.item.set_stack(host, rest)
    {
        log::error!("what a bag left was not saved: {error:?}");
    }
}

/// `func_77624_a` (`Hooks::item_tooltip`).
pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    const GREY: u32 = 0xFFAA_AAAA;
    let Some(size) = backpacks::slots(&event.stack.item().id(host)) else {
        return;
    };
    let used = event.stack.components().and_then(|components| {
        match components.as_nbt().get(&"minecraft:container".into()) {
            Some(Tag::List(items)) => Some(items.len()),
            _ => None,
        }
    });
    if let Some(mode) = mode_of(event.stack).tooltip() {
        event.lines.push((Text::literal(mode), GREY));
    }
    let line = format!("Slots: {}/{size}", used.unwrap_or(0));
    event.lines.push((Text::literal(line), GREY));
}

#[derive(Clone, Copy)]
struct Bag(&'static str);

impl Bag {
    fn size(self) -> usize {
        backpacks::slots(self.0).unwrap_or(15)
    }

    fn natural(self) -> bool {
        self.size() == 125
    }
}

#[mod_api::horizon_part]
impl ItemPart for Bag {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        if player.is_secondary_use_active(host) == Some(true) {
            switch(host, event.player, event.hand, event.stack);
        } else {
            let first = MenuReplace::CloseFirst;
            open(host, event.player, self.0, event.hand, 0, first)?;
        }
        Some(InteractionResult::Success)
    }

    /// `evaluateTileHit`: sneaking on an inventory, a receiving pack pulls and any other pushes.
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let (player, hand) = (event.click.player, event.click.hand);
        let pos = event.click.pos;
        if host.player(player)?.is_secondary_use_active(host) != Some(true) {
            return None;
        }
        let game = Game::new(host)?.with_player(player, None);
        let chest = game.level.capability(&mut *game.host, &ITEMS, pos, None)?;
        if chest.size(game.host) == 0 {
            return Some(InteractionResult::Success);
        }
        let place = ItemPlace::PlayerHand { player, hand };
        let pack = place.capability(game.host, &ITEM_ITEMS)?;
        let receive = mode_of(event.stack) == Mode::Receive;
        let (from, to) = if receive {
            (&chest, &pack)
        } else {
            (&pack, &chest)
        };
        let id = self.0;
        let done: Result<(), ()> = game.host.transaction(|host, tx| {
            for at in 0..from.size(host) {
                let count = from.amount(host, at);
                let Some(resource) = from.resource(host, at).filter(|_| count > 0) else {
                    continue;
                };
                if receive
                    && !resource
                        .to_stack(1)
                        .is_some_and(|one| takes(host, id, one.item()))
                {
                    continue;
                }
                let moved = move_into(host, tx, to, &resource, count);
                if from.extract(host, tx, at, &resource, moved) != moved {
                    return Err(());
                }
            }
            Ok(())
        });
        if done.is_err() {
            log::error!("{id} moved nothing");
        }
        Some(InteractionResult::Success)
    }

    /// `ResupplyHandler`: one item from each slot onto a partly filled stack of the player's.
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if mode_of(event.stack) != Mode::Resupply || !(0..36).contains(&event.slot) {
            return;
        }
        let since = custom_data(event.stack)
            .get("since")
            .and_then(|at| at.parse::<i64>().ok());
        let Some(player) = host.acting_player().map(|player| player.uuid()) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        let now = game.with_player(player, None).game_time();
        // An open pack is left alone: a change to its stack closes its screen.
        if since.is_some_and(|since| now - since < DELAY) || is_open(host, player) {
            return;
        }
        let place = ItemPlace::PlayerSlot {
            player,
            slot: event.slot,
        };
        let Some(pack) = place.capability(host, &ITEM_ITEMS) else {
            return;
        };
        for at in 0..pack.size(host) {
            let count = pack.amount(host, at);
            let Some(resource) = pack.resource(host, at).filter(|_| count > 0) else {
                continue;
            };
            let _: Result<(), ()> = host.transaction(|host, tx| {
                let given = top_off(host, tx, player, &resource, 1);
                if given == 0 || pack.extract(host, tx, at, &resource, given) != given {
                    return Err(());
                }
                Ok(())
            });
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for Bag {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            event.may_place &= takes(host, self.0, event.stack.item());
        }
    }

    fn menu_screen(&self, host: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let page = shown(host);
        let size = self.size();
        let slot = |at: usize| {
            let (x, y) = match size {
                125 if at / 25 != usize::from(page) => return Some([AWAY, AWAY]),
                125 => (100 + 18 * (at % 5), 21 + 18 * (at % 25 / 5)),
                45 => (8 + 18 * (at % 9), 8 + 18 * (at / 9)),
                _ => (44 + 18 * (at % 5), 19 + 18 * (at / 5)),
            };
            Some([x as f32, y as f32])
        };
        let ([width, height], [inventory_x, inventory_y]) = layout(size);
        Some(Screen {
            width,
            height,
            slots: (0..size).map(slot).collect(),
            inventory_x,
            inventory_y,
            own_labels: size != 15,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let texture = match self.size() {
            125 => "forestry:gui/apiaristinventory",
            45 => "forestry:gui/backpack_t2",
            _ => "forestry:gui/backpack",
        };
        let page = shown(host);
        let mut sheet = Page::new(event.draw, event.origin, texture, layout(self.size()).0);
        if self.natural() {
            let header = format!("Page {}/{PAGES}", page + 1);
            sheet.text(&header, [122.0, 10.0], 0xFF40_4040);
            sheet.button(LEFT, "<");
            sheet.button(RIGHT, ">");
        }
    }

    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        if !self.natural() {
            return None;
        }
        let [x, y] = event.at;
        let hit = |[left, top, w, h]: [f32; 4]| {
            (left..left + w).contains(&x) && (top..top + h).contains(&y)
        };
        [LEFT, RIGHT]
            .into_iter()
            .position(hit)
            .map(|button| button as i32)
    }

    /// `flipPage`: the screen opens again at the next page.
    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let player = event.context.player;
        let Some(now) = last(player).filter(|_| self.natural() && is_open(host, player)) else {
            return;
        };
        let page = match event.context.id {
            0 => now.page.checked_sub(1),
            1 => Some(now.page + 1).filter(|page| *page < PAGES),
            _ => None,
        };
        if let Some(page) = page {
            let stay = MenuReplace::InPlace;
            open(host, player, self.0, now.hand, page, stay);
        }
    }
}

/// The page the open screen was sent.
fn shown(host: &dyn ClientHost) -> u8 {
    let data = host.screen_extra_data();
    data.and_then(|data| data.first().copied()).unwrap_or(0)
}

/// The panel's size and where the player's inventory starts.
fn layout(slots: usize) -> ([f32; 2], [f32; 2]) {
    match slots {
        125 => ([196.0, 202.0], [18.0, 120.0]),
        45 => ([176.0, 192.0], [8.0, 109.0]),
        _ => ([176.0, 166.0], [8.0, 84.0]),
    }
}
