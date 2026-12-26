//! The menus of an anchor (one ender-pearl slot), a work cart (a 3x3 grid and its result), and a track
//! relayer or undercutter (stock slots, then phantom pattern slots). The real slots are the cart's
//! `ENTITY_ITEMS`, held in its attached data: a menu, a loader or a break reads and writes that one store.
use super::bore;
use super::cart_kinds::is_rail;
use super::cart_kinds::{self, Contents, Role};
use super::locomotive::{self, burn_of};
use super::work_carts::{self, Stock};
use mod_api::*;
use rail::bore::{BALLAST, FUEL, HEAD, Head, SLOTS as BORE_SLOTS};
use rail::locomotive::{Mode, Speed};
use rekkit_hooks::page::Page;
use rekkit_hooks::{Game, Stack};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

pub const ANCHOR: &str = "railcraft:cart_anchor";
pub const WORK: &str = "railcraft:cart_work";
pub const RELAYER: &str = "railcraft:cart_relayer";
pub const UNDERCUTTER: &str = "railcraft:cart_undercutter";
pub const BORE: &str = "railcraft:cart_bore";
pub const STEAM: &str = "railcraft:cart_steam";
const PEARL: &str = "minecraft:ender_pearl";
const PEARL_STACK: u32 = 16;
const STACK: u32 = 64;
const GRID: usize = 9;
const RESULT: usize = 9;

/// One stack in a work cart's grid. `rekkit_hooks::Stack` does not serialize, so the grid keeps this.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Held {
    pub item: String,
    pub count: u32,
    pub damage: u32,
    pub extra: Option<String>,
}

impl Held {
    fn of(stack: &Stack) -> Self {
        Self {
            item: stack.item.clone(),
            count: stack.count,
            damage: stack.damage,
            extra: stack.extra.clone(),
        }
    }

    fn stack(&self) -> Stack {
        Stack {
            item: self.item.clone(),
            count: self.count,
            damage: self.damage,
            extra: self.extra.clone(),
        }
    }
}

/// A menu open on a player: the cart it works on, its last known place, and whether it is gone.
struct Open {
    player: u128,
    window: i32,
    cart: u128,
    pos: [f64; 3],
    gone: bool,
    /// A steam locomotive's menu: its shown values go to the player when they change.
    steam: bool,
    last: Vec<i32>,
}

/// What a cart menu's screen shows that only the server knows (`locomotive::shown`).
#[derive(PayloadCodec)]
pub struct Shown {
    pub values: Vec<i32>,
}

/// The values the client last received, drawn by the steam locomotive's screen.
static SHOWN: Mutex<Vec<i32>> = Mutex::new(Vec::new());
static SENDER: OnceLock<ToClient<Shown>> = OnceLock::new();
static TICKS: AtomicU32 = AtomicU32::new(0);

static OPEN: Mutex<Vec<Open>> = Mutex::new(Vec::new());

/// Remainders a craft gave back from a cell that held several: given to the player on the next tick.
static OWED: Mutex<Vec<(u128, Stack)>> = Mutex::new(Vec::new());

/// Puts `stack` into the player's inventory slot by slot; what does not fit lands at the player's feet.
fn give(host: &mut dyn ServerHost, uuid: u128, mut stack: Stack) {
    let Some(item) = Game::new(host).and_then(|game| game.engine(&stack)) else {
        return;
    };
    let resource = ItemResource::of(&item);
    let left = host
        .transaction(|host, tx| {
            let mut left = stack.count;
            for slot in 0..36 {
                if left == 0 {
                    break;
                }
                left -=
                    ItemPlace::PlayerSlot { player: uuid, slot }.insert(host, tx, &resource, left);
            }
            Ok::<u32, ()>(left)
        })
        .unwrap_or(stack.count);
    if left == 0 {
        return;
    }
    stack.count = left;
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    if let Some(feet) = game.feet() {
        game.pop_resource(feet.map(|c| c.floor() as i32), stack);
    }
}

/// The player whose open menu works on `cart`, if one does.
fn player_of(cart: u128) -> Option<u128> {
    let open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    open.iter()
        .find(|menu| menu.cart == cart)
        .map(|menu| menu.player)
}

/// A cart's menu slots, read and written only through its attached data.
struct Slots {
    cart: u128,
}

impl Slots {
    fn load(&self, host: &mut dyn ServerHost) -> Option<(EntityRef, Contents, Role)> {
        let cart = host.entity_by_uuid(EntityUuid(self.cart))?;
        let contents = cart_kinds::held_by(host, cart)?;
        let role = cart_kinds::role_of(&contents.item)?;
        Some((cart, contents, role))
    }
}

/// A steam locomotive's six slots (`locomotive::slot`): water in, water out, burn, three fuel.
struct LocoSlots {
    cart: u128,
}

/// How much of `id` a locomotive slot takes now: water buckets in slot 0 (four at most), fuel in 2 to 5.
fn loco_room(host: &mut dyn ServerHost, cart: EntityRef, index: usize, id: &str) -> u32 {
    let accepts = match index {
        0 => id == "minecraft:water_bucket",
        1 => false,
        _ => Game::new(host).is_some_and(|game| burn_of(&game, id).is_some()),
    };
    if !accepts {
        return 0;
    }
    let limit = if index == 0 { 4 } else { STACK };
    match locomotive::slot(host, cart, index) {
        None => limit,
        Some((held, count)) if held == id => limit.saturating_sub(count),
        Some(_) => 0,
    }
}

impl ResourceHandler<ItemResource> for LocoSlots {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        6
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        let cart = host.entity_by_uuid(EntityUuid(self.cart))?;
        let (item, count) = locomotive::slot(host, cart, index)?;
        resource_of(
            host,
            &Stack {
                item,
                count,
                damage: 0,
                extra: None,
            },
        )
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        let Some(cart) = host.entity_by_uuid(EntityUuid(self.cart)) else {
            return 0;
        };
        locomotive::slot(host, cart, index).map_or(0, |(_, count)| count)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        let (Some(cart), Some(id)) = (
            host.entity_by_uuid(EntityUuid(self.cart)),
            id_of(host, resource),
        ) else {
            return 0;
        };
        loco_room(host, cart, index, &id)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let (Some(cart), Some(id)) = (
            host.entity_by_uuid(EntityUuid(self.cart)),
            id_of(host, resource),
        ) else {
            return 0;
        };
        let put = amount.min(loco_room(host, cart, index, &id));
        if put == 0 {
            return 0;
        }
        let count = locomotive::slot(host, cart, index).map_or(0, |(_, count)| count);
        locomotive::set_slot(host, cart, index, Some((id, count + put)));
        put
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some(cart) = host.entity_by_uuid(EntityUuid(self.cart)) else {
            return 0;
        };
        let Some((item, count)) = locomotive::slot(host, cart, index) else {
            return 0;
        };
        if id_of(host, resource).as_deref() != Some(item.as_str()) {
            return 0;
        }
        let taken = amount.min(count);
        let left = count - taken;
        locomotive::set_slot(host, cart, index, (left > 0).then_some((item, left)));
        taken
    }
}

/// The steam locomotive's buttons: id, rectangle in the panel (x, y, w, h), label. Java: `GuiLocomotiveSteam`.
const BUTTONS: [(i32, [f32; 4], &str); 7] = [
    (0, [7.0, 76.0, 55.0, 15.0], "Running"),
    (1, [66.0, 76.0, 45.0, 15.0], "Idle"),
    (2, [115.0, 76.0, 55.0, 15.0], "Shutdown"),
    (3, [44.0, 93.0, 12.0, 15.0], ">"),
    (4, [60.0, 93.0, 17.0, 15.0], ">>"),
    (5, [81.0, 93.0, 22.0, 15.0], ">>>"),
    (6, [107.0, 93.0, 27.0, 15.0], ">>>>"),
];

fn inside(rect: &[f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

/// The steam and water bars, then the heat bar: `shown` holds their pixels (`locomotive::shown`).
fn steam_gauges(page: &mut Page<'_>, shown: &[i32]) {
    // The steam gauge is at (17, 23) and the water gauge at (116, 23), 16 by 47, filled from the bottom.
    if let Some(&steam) = shown.first() {
        page.fluid("railcraft:steam", [17.0, 70.0], steam as f32);
    }
    if let Some(&water) = shown.get(1) {
        page.fluid("minecraft:water", [116.0, 70.0], water as f32);
    }
    // The heat bar grows up from (40, 25) in a 6 by 43 bar, 43 pixels at most.
    if let Some(&heat) = shown.get(2) {
        let heat = heat.clamp(0, 43) as f32;
        page.part(
            [40.0, 68.0 - heat],
            [176.0, 61.0 + 43.0 - heat],
            [6.0, heat],
        );
    }
}

/// The menu's panel width: the steam locomotive's sheet is wider than a container's.
fn width_of(menu: &str) -> f32 {
    match menu {
        STEAM => 192.0,
        BORE => 190.0,
        _ => 176.0,
    }
}

/// The menu a cart opens, its title and its slot count (stock or pattern slots included).
fn menu_of(item: &str, role: Role) -> Option<(&'static str, &'static str, usize)> {
    if item == bore::ITEM {
        return Some((BORE, "Tunnel Bore", BORE_SLOTS));
    }
    if let Some((pattern, stock)) = work_carts::slots(item) {
        return Some(if item == work_carts::RELAYER_ITEM {
            (RELAYER, "Track Relayer", pattern + stock)
        } else {
            (UNDERCUTTER, "Undercutter", pattern + stock)
        });
    }
    match role {
        Role::Anchor { .. } => Some((ANCHOR, "Anchor", 1)),
        Role::Work => Some((WORK, "Work Cart", GRID + 1)),
        _ => None,
    }
}

/// The slots that are the cart's `ENTITY_ITEMS`: a maintenance cart's stock, else all of the menu.
fn backed(item: &str, role: Role) -> usize {
    match work_carts::slots(item) {
        Some((_, stock)) => stock,
        None => menu_of(item, role).map_or(0, |menu| menu.2),
    }
}

fn id_of(host: &mut dyn ServerHost, resource: &ItemResource) -> Option<String> {
    Game::new(host).map(|game| game.item_id(resource.item()))
}

fn resource_of(host: &mut dyn ServerHost, stack: &Stack) -> Option<ItemResource> {
    let stack = Game::new(host)?.engine(stack)?;
    Some(ItemResource::of(&stack))
}

fn stack_of(host: &mut dyn ServerHost, resource: &ItemResource, count: u32) -> Option<Stack> {
    let stack = resource.to_stack(count)?;
    Some(Game::new(host)?.stack(&stack))
}

fn cell(contents: &Contents, index: usize) -> Option<Held> {
    contents.grid.get(index).cloned().flatten()
}

/// What a work cart's slot shows: the pearls, a grid stack, or the crafted result.
fn view(host: &mut dyn ServerHost, contents: &Contents, role: Role, index: usize) -> Option<Stack> {
    match (role, index) {
        (Role::Anchor { .. }, 0) if contents.pearls > 0 => Some(Stack {
            item: PEARL.into(),
            count: contents.pearls,
            damage: 0,
            extra: None,
        }),
        (Role::Work, RESULT) => {
            let grid: Vec<Option<Stack>> = (0..GRID)
                .map(|i| cell(contents, i).map(|held| held.stack()))
                .collect();
            Game::new(host)?.craft(&grid).map(|(made, _)| made)
        }
        (Role::Work, index) if index < GRID => cell(contents, index).map(|held| held.stack()),
        _ => None,
    }
}

/// How much of `resource` a work cart's slot takes now.
fn room(
    host: &mut dyn ServerHost,
    contents: &Contents,
    role: Role,
    index: usize,
    resource: &ItemResource,
) -> u32 {
    match (role, index) {
        (Role::Anchor { .. }, 0) if id_of(host, resource).as_deref() == Some(PEARL) => {
            PEARL_STACK.saturating_sub(contents.pearls)
        }
        (Role::Work, index) if index < GRID => match cell(contents, index) {
            None => STACK,
            Some(held) if resource_of(host, &held.stack()).as_ref() == Some(resource) => {
                STACK.saturating_sub(held.count)
            }
            Some(_) => 0,
        },
        _ => 0,
    }
}

fn is_bore(item: &str) -> bool {
    item == bore::ITEM
}

fn set_cell(contents: &mut Contents, index: usize, held: Option<Held>) {
    if contents.grid.len() < GRID {
        contents.grid.resize(GRID, None);
    }
    contents.grid[index] = held;
}

fn bore_view(host: &mut dyn ServerHost, cart: EntityRef, index: usize) -> Option<Stack> {
    let stock = bore::slot(host, cart, index)?;
    Some(Stack {
        item: stock.item,
        count: stock.count,
        damage: 0,
        extra: None,
    })
}

/// Whether bore slot `index` takes `id`: a head in the head slot, fuel in the fuel slots, ballast in the
/// ballast slots, rails in the rail slots.
fn bore_accepts(host: &mut dyn ServerHost, index: usize, id: &str) -> bool {
    if index == HEAD {
        Head::from_item(id).is_some()
    } else if FUEL.contains(&index) {
        Game::new(host).is_some_and(|game| burn_of(&game, id).is_some())
    } else if BALLAST.contains(&index) {
        rail::work_carts::is_ballast(id)
    } else {
        is_rail(id)
    }
}

/// The bore's picture follows its head (`RenderTunnelBore`). Without a head the Java draws the bare body
/// with no head part, and no block shows that, so the iron picture stays.
pub(super) fn sync_bore_display(host: &mut dyn ServerHost, cart: EntityRef) {
    let head = bore::slot(host, cart, HEAD);
    let block = match head.as_ref().and_then(|stock| Head::from_item(&stock.item)) {
        Some(Head::Steel) => "railcraft:cart_bore_steel",
        Some(Head::Diamond) => "railcraft:cart_bore_diamond",
        _ if head.is_some() => "railcraft:cart_bore_iron",
        _ => "railcraft:cart_bore",
    };
    let Some(key) = host.block_key(block) else {
        log::error!("a tunnel bore's picture is not a block: {block}");
        return;
    };
    let Some(state) = host.block_state_default(key) else {
        log::error!("a tunnel bore's picture could not be shown: {block}");
        return;
    };
    if let Some(minecart) = host.minecart(cart) {
        minecart.set_custom_display_block(host, Some(state));
    }
}

fn bore_room(
    host: &mut dyn ServerHost,
    cart: EntityRef,
    index: usize,
    resource: &ItemResource,
) -> u32 {
    let Some(id) = id_of(host, resource) else {
        return 0;
    };
    if !bore_accepts(host, index, &id) {
        return 0;
    }
    let limit = if index == HEAD { 1 } else { STACK };
    match bore::slot(host, cart, index) {
        None => limit,
        Some(stock) if stock.item == id => limit.saturating_sub(stock.count),
        Some(_) => 0,
    }
}

/// The pattern slot that says what stock slot `index` takes: a relayer's pattern 1, an undercutter's 4 and 5.
fn guide(item: &str, index: usize) -> usize {
    if item == work_carts::RELAYER_ITEM {
        1
    } else {
        4 + index
    }
}

fn stock_view(host: &mut dyn ServerHost, cart: EntityRef, index: usize) -> Option<Stack> {
    let stock = work_carts::stock(host, cart, index)?;
    Some(Stack {
        item: stock.item,
        count: stock.count,
        damage: 0,
        extra: None,
    })
}

/// How much of `resource` a stock slot takes: only the item its pattern names, one stack at most.
fn stock_room(
    host: &mut dyn ServerHost,
    cart: EntityRef,
    item: &str,
    index: usize,
    resource: &ItemResource,
) -> u32 {
    let Some(id) = id_of(host, resource) else {
        return 0;
    };
    if work_carts::pattern(host, cart, guide(item, index)).as_deref() != Some(id.as_str()) {
        return 0;
    }
    match work_carts::stock(host, cart, index) {
        None => STACK,
        Some(stock) if stock.item == id => STACK.saturating_sub(stock.count),
        Some(_) => 0,
    }
}

impl ResourceHandler<ItemResource> for Slots {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.load(host)
            .map_or(0, |(_, contents, role)| backed(&contents.item, role))
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        let (cart, contents, role) = self.load(host)?;
        let stack = if is_bore(&contents.item) {
            bore_view(host, cart, index)?
        } else if work_carts::slots(&contents.item).is_some() {
            stock_view(host, cart, index)?
        } else {
            view(host, &contents, role, index)?
        };
        resource_of(host, &stack)
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        let Some((cart, contents, role)) = self.load(host) else {
            return 0;
        };
        let shown = if is_bore(&contents.item) {
            bore_view(host, cart, index)
        } else if work_carts::slots(&contents.item).is_some() {
            stock_view(host, cart, index)
        } else {
            view(host, &contents, role, index)
        };
        shown.map_or(0, |stack| stack.count)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        let Some((cart, contents, role)) = self.load(host) else {
            return 0;
        };
        if is_bore(&contents.item) {
            bore_room(host, cart, index, resource)
        } else if work_carts::slots(&contents.item).is_some() {
            stock_room(host, cart, &contents.item, index, resource)
        } else {
            room(host, &contents, role, index, resource)
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some((cart, mut contents, role)) = self.load(host) else {
            return 0;
        };
        if is_bore(&contents.item) {
            let put = amount.min(bore_room(host, cart, index, resource));
            let Some(id) = id_of(host, resource).filter(|_| put > 0) else {
                return 0;
            };
            let count = bore::slot(host, cart, index).map_or(0, |stock| stock.count);
            bore::set_slot(
                host,
                cart,
                index,
                Some(Stock {
                    item: id,
                    count: count + put,
                }),
            );
            if index == HEAD {
                sync_bore_display(host, cart);
            }
            return put;
        }
        if work_carts::slots(&contents.item).is_some() {
            let put = amount.min(stock_room(host, cart, &contents.item, index, resource));
            if put == 0 {
                return 0;
            }
            let Some(id) = id_of(host, resource) else {
                return 0;
            };
            let count = work_carts::stock(host, cart, index).map_or(0, |stock| stock.count);
            work_carts::set_stock(
                host,
                cart,
                index,
                Some(Stock {
                    item: id,
                    count: count + put,
                }),
            );
            return put;
        }
        let put = amount.min(room(host, &contents, role, index, resource));
        if put == 0 {
            return 0;
        }
        match (role, index) {
            (Role::Anchor { .. }, 0) => contents.pearls += put,
            (Role::Work, index) if index < GRID => {
                let Some(stack) = stack_of(host, resource, put) else {
                    return 0;
                };
                let mut held = cell(&contents, index).unwrap_or_else(|| Held::of(&stack));
                held.count += put;
                set_cell(&mut contents, index, Some(held));
            }
            _ => return 0,
        }
        cart_kinds::put(host, cart, Some(contents));
        put
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some((cart, mut contents, role)) = self.load(host) else {
            return 0;
        };
        if is_bore(&contents.item) {
            let Some(stock) = bore::slot(host, cart, index) else {
                return 0;
            };
            if id_of(host, resource).as_deref() != Some(stock.item.as_str()) {
                return 0;
            }
            let taken = amount.min(stock.count);
            let left = stock.count - taken;
            bore::set_slot(
                host,
                cart,
                index,
                (left > 0).then(|| Stock {
                    item: stock.item.clone(),
                    count: left,
                }),
            );
            if index == HEAD {
                sync_bore_display(host, cart);
            }
            return taken;
        }
        if work_carts::slots(&contents.item).is_some() {
            let Some(stock) = work_carts::stock(host, cart, index) else {
                return 0;
            };
            if id_of(host, resource).as_deref() != Some(stock.item.as_str()) {
                return 0;
            }
            let taken = amount.min(stock.count);
            let left = stock.count - taken;
            let kept = (left > 0).then(|| Stock {
                item: stock.item.clone(),
                count: left,
            });
            work_carts::set_stock(host, cart, index, kept);
            return taken;
        }
        let taken = match (role, index) {
            (Role::Anchor { .. }, 0) if id_of(host, resource).as_deref() == Some(PEARL) => {
                let taken = amount.min(contents.pearls);
                contents.pearls -= taken;
                taken
            }
            (Role::Work, RESULT) => {
                let grid: Vec<Option<Stack>> = (0..GRID)
                    .map(|i| cell(&contents, i).map(|held| held.stack()))
                    .collect();
                let Some((made, kept)) = Game::new(host).and_then(|game| game.craft(&grid)) else {
                    return 0;
                };
                if resource_of(host, &made).as_ref() != Some(resource) || amount < made.count {
                    return 0;
                }
                // A remainder of a cell that still holds stacks goes to the player, so the take needs one.
                let Some(player) = player_of(self.cart) else {
                    return 0;
                };
                let mut owed = Vec::new();
                for index in 0..GRID {
                    let remainder = kept.get(index).cloned().flatten();
                    match cell(&contents, index) {
                        Some(held) if held.count > 1 => {
                            if let Some(remainder) = remainder {
                                owed.push((player, remainder));
                            }
                            set_cell(
                                &mut contents,
                                index,
                                Some(Held {
                                    count: held.count - 1,
                                    ..held
                                }),
                            );
                        }
                        Some(_) => set_cell(&mut contents, index, remainder.as_ref().map(Held::of)),
                        None => {}
                    }
                }
                OWED.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .extend(owed);
                made.count
            }
            (Role::Work, index) if index < GRID => match cell(&contents, index) {
                Some(held) if resource_of(host, &held.stack()).as_ref() == Some(resource) => {
                    let taken = amount.min(held.count);
                    let left = held.count - taken;
                    set_cell(
                        &mut contents,
                        index,
                        (left > 0).then_some(Held {
                            count: left,
                            ..held
                        }),
                    );
                    taken
                }
                _ => 0,
            },
            _ => 0,
        };
        if taken > 0 {
            cart_kinds::put(host, cart, Some(contents));
        }
        taken
    }
}

/// The menu's own part: its screen and what its slots may take.
pub struct CartMenu;

/// The screen of a menu: its slots, its panel height, the player inventory's top, and its background.
/// A menu's slots, panel height, inventory top and background texture (empty: the stock panel).
type Layout = (Vec<Option<[f32; 2]>>, f32, f32, &'static str);

fn layout(menu: &str) -> Option<Layout> {
    let at = |x: f32, y: f32| Some([x, y]);
    Some(match menu {
        ANCHOR => (
            vec![at(60.0, 24.0)],
            134.0,
            58.0,
            "railcraft:gui/gui_single_slot",
        ),
        WORK => {
            let mut slots: Vec<Option<[f32; 2]>> = (0..GRID)
                .map(|i| at(30.0 + 18.0 * (i % 3) as f32, 17.0 + 18.0 * (i / 3) as f32))
                .collect();
            slots.push(at(124.0, 35.0));
            (slots, 166.0, 84.0, "")
        }
        RELAYER => (
            vec![at(130.0, 43.0), at(26.0, 43.0), at(71.0, 43.0)],
            166.0,
            84.0,
            "railcraft:gui/gui_cart_track_relayer",
        ),
        BORE => {
            let mut slots: Vec<Option<[f32; 2]>> = vec![at(17.0, 36.0)];
            slots.extend((0..6).map(|i| at(62.0 + 18.0 * i as f32, 36.0)));
            slots.extend((0..9).map(|i| at(8.0 + 18.0 * i as f32, 72.0)));
            slots.extend((0..9).map(|i| at(8.0 + 18.0 * i as f32, 108.0)));
            (slots, 222.0, 140.0, "railcraft:gui/gui_bore")
        }
        STEAM => (
            vec![
                at(143.0, 21.0),
                at(143.0, 56.0),
                at(62.0, 39.0),
                at(89.0, 20.0),
                at(89.0, 38.0),
                at(89.0, 56.0),
            ],
            205.0,
            123.0,
            "railcraft:gui/gui_locomotive_steam",
        ),
        UNDERCUTTER => (
            vec![
                at(131.0, 45.0),
                at(131.0, 87.0),
                at(17.0, 45.0),
                at(35.0, 45.0),
                at(17.0, 87.0),
                at(35.0, 87.0),
                at(80.0, 45.0),
                at(80.0, 87.0),
            ],
            205.0,
            123.0,
            "railcraft:gui/gui_cart_undercutter",
        ),
        _ => return None,
    })
}

#[mod_api::horizon_part]
impl MenuPart for CartMenu {
    fn menu_screen(&self, _: &dyn ClientHost, event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let (slots, height, inventory_y, texture) = layout(event.menu)?;
        Some(Screen {
            width: width_of(event.menu),
            height,
            slots,
            inventory_x: 8.0,
            inventory_y,
            own_background: !texture.is_empty(),
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        if let Some((_, height, _, texture)) = layout(event.menu).filter(|l| !l.3.is_empty()) {
            let mut page = Page::new(
                event.draw,
                event.origin,
                texture,
                [width_of(event.menu), height],
            );
            if event.menu == STEAM {
                let shown = SHOWN.lock().unwrap_or_else(PoisonError::into_inner).clone();
                steam_gauges(&mut page, &shown);
                let active = |id: i32| match shown.as_slice() {
                    [.., mode, speed] => match id {
                        0..=2 => *mode == id,
                        // `Speed::ALL` is Max, Slow, Slower, Slowest; the buttons run 3 (Slowest) to 6 (Max).
                        _ => 3 + (3 - *speed) == id,
                    },
                    _ => false,
                };
                for (id, rect, label) in BUTTONS {
                    page.button(rect, label);
                    if active(id) {
                        page.fill(rect, 0x8800_0000);
                    }
                }
            }
        }
    }

    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.menu != STEAM || event.right {
            return None;
        }
        BUTTONS
            .iter()
            .find(|(_, rect, _)| inside(rect, event.at))
            .map(|(id, _, _)| *id)
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        button(host, event.context.player, event.context.id);
    }

    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        // Pattern slots are phantom: a click copies through `clicked`, nothing is placed.
        let blocked = match event.menu {
            WORK => event.slot == RESULT,
            RELAYER => event.slot >= 1,
            UNDERCUTTER => event.slot >= 2,
            _ => false,
        };
        if blocked {
            event.may_place = false;
        }
    }

    fn blockless_menu_still_valid(
        &self,
        _: &dyn LoopContext,
        event: &mut BlocklessMenuStillValidEvent<'_>,
    ) {
        let open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        event.valid = open.iter().any(|menu| {
            let far: f64 = (0..3).map(|i| (event.eye[i] - menu.pos[i]).powi(2)).sum();
            menu.player == event.player && !menu.gone && far < 64.0
        });
    }
}

/// Opens the cart's menu for `player`; its backed slots are the cart's `ENTITY_ITEMS`.
pub fn open(host: &mut dyn ServerHost, cart: EntityRef, player: u128) -> Option<InteractionResult> {
    let (menu_id, title, backed_count) = if locomotive::is_locomotive(host, cart) {
        (STEAM, "Steam Locomotive", 6)
    } else {
        let contents = cart_kinds::held_by(host, cart)?;
        let role = cart_kinds::role_of(&contents.item)?;
        let (menu_id, title, _) = menu_of(&contents.item, role)?;
        (menu_id, title, backed(&contents.item, role))
    };
    let key = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(&*host) == menu_id)?;
    let target = host.player(player)?;
    let window = target
        .open_mod_menu(
            host,
            key,
            Text::literal(title),
            Vec::new(),
            None,
            MenuReplace::CloseFirst,
        )
        .ok()??;
    let places = (0..backed_count)
        .map(|slot| MenuSlotPlace::EntityItems { entity: cart, slot })
        .collect();
    if let Err(refusal) = target.back_mod_menu_slots(host, window, places) {
        log::warn!("a cart menu was not backed: {refusal:?}");
        return None;
    }
    let pos = cart.position(&*host)?;
    let cart = cart.uuid(host)?;
    OPEN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(Open {
            player,
            window,
            cart,
            pos,
            gone: false,
            steam: menu_id == STEAM,
            last: Vec::new(),
        });
    Some(InteractionResult::SuccessServer)
}

/// A click on a pattern slot of a maintenance cart's menu: a phantom copy of the carried item.
pub fn clicked(host: &mut dyn ServerHost, uuid: u128, window: i32, slot: i32, button: i32) {
    let Ok(slot) = usize::try_from(slot) else {
        return;
    };
    let cart_uuid = {
        let open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        open.iter()
            .find(|menu| menu.player == uuid && menu.window == window)
            .map(|menu| menu.cart)
    };
    let Some(cart) = cart_uuid.and_then(|uuid| host.entity_by_uuid(EntityUuid(uuid))) else {
        return;
    };
    let Some(contents) = cart_kinds::held_by(host, cart) else {
        return;
    };
    let Some((pattern, stock)) = work_carts::slots(&contents.item) else {
        return;
    };
    let Some(n) = slot.checked_sub(stock).filter(|n| *n < pattern) else {
        return;
    };
    let carried = host
        .menu(uuid, window)
        .and_then(|menu| ItemPlace::PlayerCursor { menu }.stack(host));
    let held = match carried {
        Some(stack) => Game::new(host).map(|game| game.stack(&stack)),
        None => None,
    };
    work_carts::pattern_click(host, cart, n, held.as_ref(), button == 1);
    let mut items: Vec<Option<ItemStack>> = Vec::new();
    for index in 0..stock {
        let shown = work_carts::stock(host, cart, index);
        items.push(shown.and_then(|s| {
            Game::new(host)?.engine(&Stack {
                item: s.item,
                count: s.count,
                damage: 0,
                extra: None,
            })
        }));
    }
    for index in 0..pattern {
        let name = work_carts::pattern(host, cart, index);
        items.push(name.and_then(|item| {
            Game::new(host)?.engine(&Stack {
                item,
                count: 1,
                damage: 0,
                extra: None,
            })
        }));
    }
    if let Err(refusal) = host.menu_set_items(uuid, window, items) {
        log::warn!("a cart menu did not show its pattern: {refusal:?}");
    }
}

/// Each tick: the given-back remainders, and where each open menu's cart is now, and whether it is gone.
pub fn sweep(host: &mut dyn ServerHost) {
    let owed = std::mem::take(&mut *OWED.lock().unwrap_or_else(PoisonError::into_inner));
    for (uuid, stack) in owed {
        give(host, uuid, stack);
    }
    // The shown values go out every second tick at most, and only when they changed.
    let send = TICKS.fetch_add(1, Ordering::Relaxed).is_multiple_of(2);
    let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    for menu in open.iter_mut() {
        match host.entity_by_uuid(EntityUuid(menu.cart)) {
            Some(cart) => {
                if let Some(pos) = cart.position(&*host) {
                    menu.pos = pos;
                }
                if send
                    && menu.steam
                    && let Some(values) = locomotive::shown(host, cart)
                    && values != menu.last
                    && let Some(sender) = SENDER.get()
                    && let Some(player) = host.player(menu.player)
                    && sender
                        .send(
                            host,
                            player,
                            &Shown {
                                values: values.clone(),
                            },
                        )
                        .is_ok()
                {
                    menu.last = values;
                }
            }
            None => menu.gone = true,
        }
    }
}

/// A menu closed: a work cart's grid goes back to the player, and the menu is forgotten.
pub fn closed(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    let found = {
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        let at = open
            .iter()
            .position(|menu| menu.player == uuid && menu.window == window);
        at.map(|at| open.remove(at))
    };
    let Some(menu) = found else {
        return;
    };
    let Some(cart) = host.entity_by_uuid(EntityUuid(menu.cart)) else {
        return;
    };
    let Some(mut contents) = cart_kinds::held_by(host, cart) else {
        return;
    };
    let cells: Vec<Held> = (0..GRID).filter_map(|i| cell(&contents, i)).collect();
    if cells.is_empty() {
        return;
    }
    contents.grid = vec![None; GRID];
    cart_kinds::put(host, cart, Some(contents));
    for held in cells {
        give(host, uuid, held.stack());
    }
}

/// A button of a steam locomotive's menu: its mode or speed (`GuiLocomotiveSteam#actionPerformed`).
pub fn button(host: &mut dyn ServerHost, player: u128, id: i32) {
    let cart_uuid = {
        let open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        open.iter()
            .find(|menu| menu.player == player)
            .map(|menu| menu.cart)
    };
    let Some(cart) = cart_uuid.and_then(|uuid| host.entity_by_uuid(EntityUuid(uuid))) else {
        return;
    };
    if !locomotive::is_locomotive(host, cart) {
        return;
    }
    let Some(mut game) = Game::new(host).map(|game| game.with_player(player, None)) else {
        return;
    };
    match id {
        0 => locomotive::set_mode(&mut game, cart, Mode::Running),
        1 => locomotive::set_mode(&mut game, cart, Mode::Idle),
        2 => locomotive::set_mode(&mut game, cart, Mode::Shutdown),
        3 => locomotive::set_speed(&mut game, cart, Speed::Slowest),
        4 => locomotive::set_speed(&mut game, cart, Speed::Slower),
        5 => locomotive::set_speed(&mut game, cart, Speed::Slow),
        6 => locomotive::set_speed(&mut game, cart, Speed::Max),
        _ => {}
    }
}

/// The server stopped: no menu is open any more.
pub fn stopped() {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

pub fn register(r: &mut dyn Registrar) {
    r.entity_capability(&ENTITY_ITEMS, "minecraft:minecart", |host, cart, ()| {
        let uuid = cart.uuid(host)?;
        if locomotive::is_locomotive(host, cart) {
            let handler: Box<dyn ResourceHandler<ItemResource>> =
                Box::new(LocoSlots { cart: uuid });
            return Some(handler);
        }
        cart_kinds::held_by(host, cart)?;
        let handler: Box<dyn ResourceHandler<ItemResource>> = Box::new(Slots { cart: uuid });
        Some(handler)
    });
    for menu in [ANCHOR, WORK, RELAYER, UNDERCUTTER, BORE, STEAM] {
        r.menu_part(menu, CartMenu);
    }
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let shown = view.play_to_client_typed::<Shown>(
        PayloadId("railcraft:cart_menu".into()),
        |value, _cx| {
            *SHOWN.lock().unwrap_or_else(PoisonError::into_inner) = value.values;
            Ok(())
        },
    );
    let _ = SENDER.set(shown);
}
