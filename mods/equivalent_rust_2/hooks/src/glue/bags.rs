//! The alchemical bags and the loot ball.
//!
//! A bag's contents belong to the player and the colour, not the stack: they live in the player's
//! `PlayerPersisted` data (under `equivalent_rust_2:bags`), so a restart or a death keeps them.
//! The screen holds no copy: every click and every tick loads the bags, changes them and saves them
//! before any item moves, and the screen is pushed again afterwards. An item leaves a slot, the world
//! or the inventory only in the step that saves it, so a failed save moves nothing.
//! The loot ball is one `loot_ball` item whose custom data `droplist` lists the drops of one use
//! (`ball`, `opened`). A bag takes the drops in (`take_drops`), a player who picks the ball up has
//! them put into the inventory (`open_carried`), and the catalysts drop one ball per use (`drop_ball`).

use ee2::charge;
use ee2::chest;
use ee2::condenser;
use ee2::item::Item;
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Game, Stack, bridge, machine};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, PoisonError};

use super::{charged, density, kit};

const LOOT: &str = "equivalent_rust_2:loot_ball";
/// The custom data key a loot ball keeps its drops under, as a JSON list of `Drop`.
const DROPS: &str = "droplist";
const KEPT: &str = "PlayerPersisted";
const SAVED: &str = "equivalent_rust_2:bags";
const MENU: &str = "equivalent_rust_2:alchemical_bag";
const TITLE: &str = "Alchemical Bag";
const SIZE: [f32; 2] = [255.0, 230.0];
/// The bag's slots, eight rows of thirteen.
const SLOTS: usize = 104;
/// The slot that takes what the others cannot hold (`PushStack`).
const OVERFLOW: usize = 103;
const MAX_STACK: u32 = 64;
/// Colour index = the 1.2.5 wool damage.
const COLOURS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];
const PULL_RADIUS: f64 = 10.0;
const GRAB_RADIUS: f64 = 0.55;
const TALISMAN: &str = "equivalent_rust_2:talisman_of_repair";
const VOID_RING: &str = "equivalent_rust_2:void_ring";
const BLACK_HOLE: &str = "equivalent_rust_2:black_hole_band";
const ETERNAL: &str = "equivalent_rust_2:gem_of_eternal_density";
/// ClickType ids: a pickup and a shift-click; every other mode is refused.
const PICKUP: i32 = 0;
const QUICK_MOVE: i32 = 1;
/// The menu's own slots; the player's inventory follows them.
const INVENTORY: usize = SLOTS;

/// The windows open on a bag: (player, window, colour). In memory only.
static OPEN: Mutex<Vec<(u128, i32, usize)>> = Mutex::new(Vec::new());

/// One colour's bag: its slots and the timer of its repair pass (the original's `repairTimer`).
#[derive(Clone, Default, Serialize, Deserialize)]
struct Bag {
    #[serde(default, with = "saved")]
    slots: Vec<Option<Item>>,
    #[serde(default)]
    repair_timer: i32,
}

/// The player's bags, by colour; a colour never opened or carried has no entry.
#[derive(Default, Serialize, Deserialize)]
struct Bags {
    #[serde(default)]
    bags: BTreeMap<usize, Bag>,
}

impl Bags {
    fn bag(&mut self, colour: usize) -> &mut Bag {
        let bag = self.bags.entry(colour).or_default();
        bag.slots.resize(SLOTS, None);
        bag
    }
}

/// The saved form of a bag's stacks: each with its klein points (max damage is filled in on load).
mod saved {
    use ee2::item::Item;
    use rekkit_core::inventory::ItemStack;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    struct Saved {
        stack: ItemStack,
        #[serde(default)]
        points: i32,
    }

    pub fn serialize<S: Serializer>(
        slots: &[Option<Item>],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        slots
            .iter()
            .map(|slot| {
                slot.as_ref().map(|item| Saved {
                    stack: item.stack.clone(),
                    points: item.points,
                })
            })
            .collect::<Vec<Option<Saved>>>()
            .serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<Option<Item>>, D::Error> {
        let saved = Vec::<Option<Saved>>::deserialize(deserializer)?;
        Ok(saved
            .into_iter()
            .map(|slot| {
                slot.map(|saved| Item {
                    stack: saved.stack,
                    max_damage: 0,
                    points: saved.points,
                })
            })
            .collect())
    }
}

/// The player's bags, or none yet. None when the saved data cannot be read: then nothing is written.
fn load(game: &Game, player: PlayerRef) -> Option<Bags> {
    let data = player.persistent_data(&*game.host)?;
    let mut bags = match data.get(&KEPT.into()) {
        Some(Tag::Compound(kept)) => match kept.get(&SAVED.into()) {
            Some(Tag::Compound(own)) => machine::load::<Bags>(own)?,
            _ => Bags::default(),
        },
        _ => Bags::default(),
    };
    for bag in bags.bags.values_mut() {
        fill(game, &mut bag.slots);
    }
    Some(bags)
}

/// Saves the bags with the player, beside what other mods keep there.
fn save(host: &mut dyn ServerHost, player: PlayerRef, bags: &Bags) -> Result<(), ()> {
    let mut data = player.persistent_data(host).ok_or(())?;
    let mut kept = match data.get(&KEPT.into()) {
        Some(Tag::Compound(kept)) => kept.clone(),
        _ => Compound::default(),
    };
    let mut own = Compound::default();
    machine::store(&mut own, bags);
    kept.insert(SAVED.into(), Tag::Compound(own));
    data.insert(KEPT.into(), Tag::Compound(kept));
    player.set_persistent_data(host, data).map_err(|_| ())
}

/// The max damage of each loaded item, which the repair pass needs and the save does not keep.
fn fill(game: &Game, slots: &mut [Option<Item>]) {
    for item in slots.iter_mut().flatten() {
        item.max_damage = game
            .key(item.id())
            .and_then(|key| game.host.max_damage(key))
            .unwrap_or(0);
        // Older saves marked a ring that is on with 1 damage: the engine refuses that, and the whole bag showed empty.
        if item.max_damage == 0 {
            item.stack.damage = 0;
        }
    }
}

fn colour_of(id: &str) -> Option<usize> {
    let name = id
        .strip_prefix("equivalent_rust_2:")?
        .strip_suffix("_alchemical_bag")?;
    COLOURS.iter().position(|colour| *colour == name)
}

/// The colours of the bags in the player's 36 main-inventory slots, one per stack, in slot order.
fn carried(game: &mut Game, uuid: u128) -> Vec<usize> {
    (0..36)
        .filter_map(|slot| {
            let stack = ItemPlace::PlayerSlot { player: uuid, slot }.stack(&mut *game.host)?;
            colour_of(&game.item_id(stack.item()))
        })
        .collect()
}

/// Reports whether the bag holds the talisman, and the void or attraction ring.
fn scan(slots: &[Option<Item>]) -> (bool, bool) {
    let (mut repair, mut void) = (false, false);
    for item in slots.iter().flatten() {
        match item.id() {
            TALISMAN => repair = true,
            VOID_RING | BLACK_HOLE => void = true,
            _ => {}
        }
    }
    (repair, void)
}

/// Switches on the rings and the density gem a bag holds, as the original does (its damage bit 1).
fn switch_rings(game: &Game, slots: &mut [Option<Item>]) {
    for slot in slots.iter_mut().flatten() {
        if !matches!(slot.id(), VOID_RING | BLACK_HOLE | ETERNAL) {
            continue;
        }
        let Some(mut stack) = kit::made(game, slot) else {
            continue;
        };
        if charged::state_of(game, &stack).is_some_and(|held| !held.state.active) {
            charged::switch_on(game, &mut stack);
            *slot = kit::seen(game, &stack);
        }
    }
}

/// `onUpdate` of one carried bag: the rings are switched on, and while a talisman of repair is in it,
/// every 20 ticks each damaged, uncharged item in it takes one point of repair. True when its void or
/// attraction ring makes it the one that pulls.
fn bag_tick(bag: &mut Bag) -> bool {
    let (repair, void) = scan(&bag.slots);
    if repair && chest::repair_due(&mut bag.repair_timer) {
        for item in bag.slots.iter_mut().flatten() {
            let charged = charge::kind(item.id()).is_some();
            if chest::mends(u32::from(item.stack.damage), item.max_damage, charged) {
                item.stack.damage -= 1;
            }
        }
    }
    void
}

/// `PushStack`: merges `item` onto the bag's stacks of its kind, then fills empty slots; slot 103
/// takes what 0-102 cannot hold. What does not fit comes back.
fn push(slots: &mut [Option<Item>], item: Item) -> Option<Item> {
    let mut rest = Some(item);
    for range in [0..OVERFLOW, OVERFLOW..SLOTS] {
        for merge in [true, false] {
            for slot in &mut slots[range.clone()] {
                let item = rest.take()?;
                rest = put(slot, item, merge);
            }
        }
    }
    rest
}

/// Puts as much of `item` into `slot` as it takes: onto its own stack when `merge`, else into an
/// empty slot. What does not fit comes back.
fn put(slot: &mut Option<Item>, mut item: Item, merge: bool) -> Option<Item> {
    match slot.as_mut() {
        Some(there) if merge && there.same(&item) => {
            let moved = MAX_STACK
                .saturating_sub(there.stack.count)
                .min(item.stack.count);
            there.stack.count += moved;
            item.stack.count -= moved;
            (item.stack.count > 0).then_some(item)
        }
        Some(_) => Some(item),
        None if !merge => {
            let moved = item.stack.count.min(MAX_STACK);
            *slot = Some(item.with_count(moved));
            item.stack.count -= moved;
            (item.stack.count > 0).then_some(item)
        }
        None => Some(item),
    }
}

/// `doAttraction`: the bag that pulls moves the item entities within 10 blocks toward the player, and
/// returns what the entities in the grab box can give it. Nothing is discarded here: see `commit`.
fn attract(
    game: &mut Game,
    player: PlayerRef,
    slots: &mut [Option<Item>],
) -> Vec<(EntityRef, Option<Item>)> {
    let Some(at) = player.entity().position(&*game.host) else {
        return Vec::new();
    };
    let centre = at.map(|c| c + 0.5);
    for entity in within(
        game,
        at.map(|c| c - PULL_RADIUS),
        at.map(|c| c + PULL_RADIUS),
    ) {
        if game.host.item_entity(entity).is_none() {
            continue;
        }
        let (Some(here), Some(motion)) =
            (entity.position(&*game.host), entity.velocity(&*game.host))
        else {
            continue;
        };
        let pull = condenser::pull(here, centre);
        entity.set_velocity(game.host, std::array::from_fn(|i| motion[i] + pull[i]));
    }
    let mut grabs = Vec::new();
    for entity in within(
        game,
        at.map(|c| c - GRAB_RADIUS),
        at.map(|c| c + GRAB_RADIUS),
    ) {
        grabs.extend(grab(game, entity, slots));
    }
    grabs
}

fn within(game: &Game, low: [f64; 3], high: [f64; 3]) -> Vec<EntityRef> {
    game.level
        .entities_in(&*game.host, low, high)
        .unwrap_or_default()
}

/// Takes what fits of one item entity into the slots. None when the entity is not one to take.
fn grab(
    game: &mut Game,
    entity: EntityRef,
    slots: &mut [Option<Item>],
) -> Option<(EntityRef, Option<Item>)> {
    let item = game.host.item_entity(entity)?;
    let Some(lying) = item.stack(&*game.host) else {
        // a dead item: the original discards it
        entity.discard(game.host);
        return None;
    };
    if let Some(drops) = opened(&game.stack(&lying)) {
        return take_drops(game, entity, slots, drops);
    }
    let seen = kit::seen(game, &lying);
    // An item the engine cannot make again stays where it is, rather than leave the bag half-saved.
    kit::made(game, &seen)?;
    Some((entity, push(slots, seen)))
}

/// `GrabItems` of a loot ball: its drops go into the bag, and what does not fit stays in the ball.
/// The ball is only changed when it can be made again, so nothing is lost or duplicated.
fn take_drops(
    game: &mut Game,
    entity: EntityRef,
    slots: &mut [Option<Item>],
    drops: Vec<Stack>,
) -> Option<(EntityRef, Option<Item>)> {
    // Checked before any slot moves: the ball must be makeable for what stays.
    ball(game, &[])?;
    let mut rest = Vec::new();
    for drop in drops {
        let Some(stack) = game.engine(&drop) else {
            rest.push(drop);
            continue;
        };
        if let Some(left) = push(slots, kit::seen(game, &stack)) {
            rest.push(Stack {
                item: left.id().to_string(),
                count: left.stack.count,
                damage: u32::from(left.stack.damage),
                extra: left.stack.extra.clone(),
            });
        }
    }
    if rest.is_empty() {
        return Some((entity, None));
    }
    let stack = game.engine(&ball(game, &rest)?)?;
    Some((entity, Some(kit::seen(game, &stack))))
}

/// The loot ball holding `drops`: one `loot_ball` whose custom data lists them.
pub(super) fn ball(game: &Game, drops: &[Stack]) -> Option<Stack> {
    let list: Vec<Drop> = drops.iter().map(Drop::from).collect();
    let json = ::serde_json::to_string(&list).ok()?;
    let mut stack = game.engine(&Stack {
        item: LOOT.into(),
        count: 1,
        damage: 0,
        extra: None,
    })?;
    bridge::set_custom_data(&mut stack, &HashMap::from([(DROPS.into(), json)]), None);
    Some(game.stack(&stack))
}

/// The drops a loot ball holds. None when the stack is not a loot ball with a readable list, so it
/// stays an ordinary item.
fn opened(stack: &Stack) -> Option<Vec<Stack>> {
    if stack.item != LOOT {
        return None;
    }
    let text = bridge::custom_data_text(stack.extra.as_deref()).remove(DROPS)?;
    let list: Vec<Drop> = ::serde_json::from_str(&text).ok()?;
    Some(list.into_iter().map(Stack::from).collect())
}

/// A drop as the ball's custom data keeps it.
#[derive(Serialize, Deserialize)]
struct Drop {
    id: String,
    count: u32,
    damage: u32,
    extra: Option<String>,
}

impl From<&Stack> for Drop {
    fn from(stack: &Stack) -> Self {
        Drop {
            id: stack.item.clone(),
            count: stack.count,
            damage: stack.damage,
            extra: stack.extra.clone(),
        }
    }
}

impl From<Drop> for Stack {
    fn from(drop: Drop) -> Self {
        Stack {
            item: drop.id,
            count: drop.count,
            damage: drop.damage,
            extra: drop.extra,
        }
    }
}

/// `ejectDropList`: the pile of one use falls at `pos` as one loot ball. Loose drops when no ball
/// can be made.
pub(super) fn drop_ball(game: &mut Game, pos: [i32; 3], pile: Vec<Option<Stack>>) {
    let drops: Vec<Stack> = pile.into_iter().flatten().collect();
    if drops.is_empty() {
        return;
    }
    match ball(game, &drops) {
        Some(stack) => game.pop_resource(pos, stack),
        None => drops
            .into_iter()
            .for_each(|drop| game.pop_resource(pos, drop)),
    }
}

/// `PickupHandler`: a loot ball in the player's 36 slots opens into the inventory. Each drop fills
/// the inventory as far as it goes; only the remainder falls at the player's feet.
fn open_carried(game: &mut Game, uuid: u128) {
    let Some(feet) = game.feet() else {
        return;
    };
    let pos = feet.map(|c| c.floor() as i32);
    for slot in 0..36 {
        let place = ItemPlace::PlayerSlot { player: uuid, slot };
        let Some(held) = place.stack(&mut *game.host) else {
            continue;
        };
        let Some(drops) = opened(&game.stack(&held)) else {
            continue;
        };
        // A drop the engine cannot make again keeps the ball closed: nothing is lost.
        let made: Option<Vec<_>> = drops.iter().map(|drop| game.engine(drop)).collect();
        let Some(made) = made else {
            continue;
        };
        if game
            .host
            .transaction(|host, tx| set(host, tx, &place, Some(&held), None))
            .is_err()
        {
            continue;
        }
        for (drop, stack) in drops.into_iter().zip(made) {
            let kind = ItemResource::of(&stack);
            let mut left = drop.count;
            // The stacks already there first, then the empty slots.
            for started in [true, false] {
                for slot in 0..36 {
                    let into = ItemPlace::PlayerSlot { player: uuid, slot };
                    if left == 0 || into.stack(&mut *game.host).is_some() != started {
                        continue;
                    }
                    let went = game
                        .host
                        .transaction(|host, tx| Ok::<u32, ()>(into.insert(host, tx, &kind, left)));
                    left -= went.unwrap_or(0).min(left);
                }
            }
            if left > 0 {
                game.pop_resource(
                    pos,
                    Stack {
                        count: left,
                        ..drop
                    },
                );
            }
        }
    }
}

/// Applies the grabs once the bags are saved: a fully taken entity is removed, a partly taken one
/// keeps what is left.
fn commit(game: &mut Game, grabs: Vec<(EntityRef, Option<Item>)>) {
    for (entity, rest) in grabs {
        match rest {
            None => {
                entity.discard(game.host);
            }
            Some(rest) => {
                if let (Some(item), Some(stack)) =
                    (game.host.item_entity(entity), kit::made(game, &rest))
                {
                    let _ = item.set_stack(game.host, stack);
                }
            }
        }
    }
}

/// Server tick of a player: what the bags they carry do.
pub fn player_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    open_carried(&mut game, uuid);
    let colours = carried(&mut game, uuid);
    if colours.is_empty() {
        return;
    }
    let Some(mut bags) = load(&game, player) else {
        return;
    };
    let mut voiding = Vec::new();
    for &colour in &colours {
        let bag = bags.bag(colour);
        switch_rings(&game, &mut bag.slots);
        if bag_tick(bag) {
            voiding.push(colour);
        }
        density::condense_in(&game, &mut bag.slots, 0);
    }
    // Only the lowest-coloured carried bag with a void or attraction ring pulls, as the original.
    let grabs = match colours
        .iter()
        .copied()
        .filter(|c| voiding.contains(c))
        .min()
    {
        Some(colour) => attract(&mut game, player, &mut bags.bag(colour).slots),
        None => Vec::new(),
    };
    if save(&mut *game.host, player, &bags).is_err() {
        return;
    }
    commit(&mut game, grabs);
    refresh(&mut game, uuid, &bags);
}

/// Shows the new contents to every window the player has open.
fn refresh(game: &mut Game, uuid: u128, bags: &Bags) {
    let open: Vec<(i32, usize)> = OPEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .filter(|entry| entry.0 == uuid)
        .map(|entry| (entry.1, entry.2))
        .collect();
    for (window, colour) in open {
        let items = pictures(game, bags, colour);
        let _ = game.host.menu_set_items(uuid, window, items);
    }
}

/// The bag's slots as the client shows them.
fn pictures(game: &Game, bags: &Bags, colour: usize) -> Vec<Option<ItemStack>> {
    let slots = bags
        .bags
        .get(&colour)
        .map_or(&[][..], |bag| bag.slots.as_slice());
    (0..SLOTS)
        .map(|slot| {
            slots
                .get(slot)
                .and_then(Option::as_ref)
                .and_then(|item| kit::made(game, item))
        })
        .collect()
}

/// Opens the bag of `colour` for `uuid` and shows what it holds.
fn open(host: &mut dyn ServerHost, uuid: u128, colour: usize) {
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
        None,
        MenuReplace::CloseFirst,
    );
    let Ok(Some(window)) = opened else {
        return;
    };
    OPEN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push((uuid, window, colour));
    let Some(game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let Some(bags) = game
        .host
        .player(uuid)
        .and_then(|player| load(&game, player))
    else {
        return;
    };
    let items = pictures(&game, &bags, colour);
    let _ = game.host.menu_set_items(uuid, window, items);
}

/// Which bag a window of `uuid` shows, if it is one.
fn colour_open(uuid: u128, window: i32) -> Option<usize> {
    OPEN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|entry| entry.0 == uuid && entry.1 == window)
        .map(|entry| entry.2)
}

/// A click in a bag's window: only its own window, only PICKUP and QUICK_MOVE with button 0 or 1.
pub fn clicked(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    slot: i32,
    button: i32,
    mode: i32,
) {
    let Some(colour) = colour_open(uuid, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(slot) else {
        return;
    };
    if !matches!(mode, PICKUP | QUICK_MOVE) || !matches!(button, 0 | 1) {
        return;
    }
    let Some(menu) = host.menu(uuid, window) else {
        return;
    };
    let click = Click {
        slot,
        right: button == 1,
        quick: mode == QUICK_MOVE,
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let Some(player) = game.host.player(uuid) else {
        return;
    };
    let Some(mut bags) = load(&game, player) else {
        return;
    };
    let Some(edit) = edit(&mut game, &mut bags, colour, uuid, menu.cursor(), click) else {
        return;
    };
    let committed = game.host.transaction(|host, tx| {
        save(host, player, &bags)?;
        for (place, old, new) in &edit.places {
            set(host, tx, place, old.as_ref(), new.as_ref())?;
        }
        edit.gives
            .iter()
            .try_for_each(|stack| give(host, tx, uuid, stack))
    });
    if committed.is_err() {
        return;
    }
    let items = pictures(&game, &bags, colour);
    let _ = game.host.menu_set_items(uuid, window, items);
}

/// The window closed: it is no longer a bag's. The contents stay in the saved bags.
pub fn closed(uuid: u128, window: i32) {
    OPEN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retain(|entry| (entry.0, entry.1) != (uuid, window));
}

/// The server stopped: no window is open any more.
pub fn stopped() {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// One click: which slot, the right button, and shift.
struct Click {
    slot: usize,
    right: bool,
    quick: bool,
}

/// What one click changes: the engine places it writes, and the stacks it gives the inventory.
#[derive(Default)]
struct Edit {
    places: Vec<(ItemPlace, Option<ItemStack>, Option<ItemStack>)>,
    gives: Vec<ItemStack>,
}

/// The change one click makes to the bags (in memory) and to the menu's places. None when it
/// changes nothing, or cannot be made without losing an item.
fn edit(
    game: &mut Game,
    bags: &mut Bags,
    colour: usize,
    uuid: u128,
    cursor: ItemPlace,
    click: Click,
) -> Option<Edit> {
    let cursor_raw = cursor.stack(&mut *game.host);
    let mut held = cursor_raw.as_ref().map(|stack| kit::seen(game, stack));
    if click.slot < INVENTORY {
        return bag_click(
            game,
            bags.bag(colour),
            uuid,
            cursor,
            cursor_raw,
            held,
            click,
        );
    }
    let place = ItemPlace::PlayerSlot {
        player: uuid,
        slot: inventory_slot(click.slot - INVENTORY)?,
    };
    let raw = place.stack(&mut *game.host);
    let mut item = raw.as_ref().map(|stack| kit::seen(game, stack));
    if click.quick {
        let moving = item?;
        let count = moving.stack.count;
        let rest = push(&mut bags.bag(colour).slots, moving);
        let left = rest.as_ref().map_or(0, |rest| rest.stack.count);
        if left == count {
            return None;
        }
        let rest_raw = to_raw(game, rest.as_ref())?;
        return Some(Edit {
            places: vec![(place, raw, rest_raw)],
            gives: Vec::new(),
        });
    }
    if !trade(&mut item, &mut held, click.right) {
        return None;
    }
    let raw_new = to_raw(game, item.as_ref())?;
    let cursor_new = to_raw(game, held.as_ref())?;
    Some(Edit {
        places: vec![(place, raw, raw_new), (cursor, cursor_raw, cursor_new)],
        gives: Vec::new(),
    })
}

/// A click on one of the bag's own slots.
fn bag_click(
    game: &mut Game,
    bag: &mut Bag,
    uuid: u128,
    cursor: ItemPlace,
    cursor_raw: Option<ItemStack>,
    mut held: Option<Item>,
    click: Click,
) -> Option<Edit> {
    if click.quick {
        let stack = bag.slots[click.slot].take()?;
        let raw = kit::made(game, &stack)?;
        if room(game, uuid, &raw) < raw.count() {
            bag.slots[click.slot] = Some(stack);
            return None;
        }
        return Some(Edit {
            places: Vec::new(),
            gives: vec![raw],
        });
    }
    if !trade(&mut bag.slots[click.slot], &mut held, click.right) {
        return None;
    }
    let cursor_new = to_raw(game, held.as_ref())?;
    Some(Edit {
        places: vec![(cursor, cursor_raw, cursor_new)],
        gives: Vec::new(),
    })
}

/// The engine stack of a slot's item: None for an empty slot, and None overall when it cannot be made.
fn to_raw(game: &Game, item: Option<&Item>) -> Option<Option<ItemStack>> {
    match item {
        None => Some(None),
        Some(item) => kit::made(game, item).map(Some),
    }
}

/// Vanilla's left or right click between a slot and the cursor (right: one, or half). False, and
/// nothing changed, when the click does nothing.
fn trade(slot: &mut Option<Item>, cursor: &mut Option<Item>, right: bool) -> bool {
    match (slot.take(), cursor.take()) {
        (None, None) => false,
        (Some(there), None) => {
            let take = if right {
                there.stack.count.div_ceil(2)
            } else {
                there.stack.count
            };
            let left = there.stack.count - take;
            *cursor = Some(there.with_count(take));
            if left > 0 {
                *slot = Some(there.with_count(left));
            }
            true
        }
        (None, Some(held)) => {
            let put = if right {
                1
            } else {
                held.stack.count.min(MAX_STACK)
            };
            *slot = Some(held.with_count(put));
            let left = held.stack.count - put;
            if left > 0 {
                *cursor = Some(held.with_count(left));
            }
            true
        }
        (Some(there), Some(held)) if there.same(&held) => {
            let want = if right { 1 } else { held.stack.count };
            let put = want.min(MAX_STACK.saturating_sub(there.stack.count));
            if put == 0 {
                *slot = Some(there);
                *cursor = Some(held);
                return false;
            }
            *slot = Some(there.with_count(there.stack.count + put));
            let left = held.stack.count - put;
            if left > 0 {
                *cursor = Some(held.with_count(left));
            }
            true
        }
        (Some(there), Some(held)) if !right && held.stack.count <= MAX_STACK => {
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

/// The menu's slots after the player's inventory: main 9-35 first, then the hotbar, as the engine has them.
fn inventory_slot(index: usize) -> Option<i32> {
    match index {
        0..27 => i32::try_from(index + 9).ok(),
        27..36 => i32::try_from(index - 27).ok(),
        _ => None,
    }
}

/// How many of `stack` the player's 36 slots still take.
fn room(game: &mut Game, uuid: u128, stack: &ItemStack) -> u32 {
    let wanted = ItemResource::of(stack);
    let most = MAX_STACK;
    (0..36)
        .map(|slot| ItemPlace::PlayerSlot { player: uuid, slot }.stack(&mut *game.host))
        .map(|there| match there {
            None => most,
            Some(there) if ItemResource::of(&there) == wanted => most.saturating_sub(there.count()),
            Some(_) => 0,
        })
        .sum()
}

/// Puts `stack` into the player's inventory, all of it or the transaction fails.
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

struct BagMenu;

#[mod_api::horizon_part]
impl MenuPart for BagMenu {
    /// Every click is the mod's own (`clicked`); this only keeps the client from predicting one.
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = false;
        }
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        // eight rows of thirteen from (12, 5), 18 apart, as the original's alchemical chest
        let places: Vec<[f32; 2]> = (0..SLOTS)
            .map(|i| [12.0 + 18.0 * (i % 13) as f32, 5.0 + 18.0 * (i / 13) as f32])
            .collect();
        Some(kit::screen(SIZE, &places, [48.0, 152.0]))
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        Page::new(
            event.draw,
            event.origin,
            "equivalent_rust_2:gui/alchest",
            SIZE,
        );
    }
}

/// One colour's bag item: right click opens its screen.
struct BagItem(usize);

#[mod_api::horizon_part]
impl ItemPart for BagItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        open(host, event.player, self.0);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, BagMenu);
    for (colour, name) in COLOURS.iter().enumerate() {
        let item = r.item_key(&format!("equivalent_rust_2:{name}_alchemical_bag"));
        r.item_part(item, BagItem(colour));
    }
}
