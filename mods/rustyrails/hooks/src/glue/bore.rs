//! The tunnel bore on the engine. The rules in `rail::bore` decide each step; this file reads the track and the
//! blocks ahead, stocks from the linked carts, mines and places, and keeps the bore's state on the cart. Called
//! from `cart_kinds::before_tick` for `ITEM`.
//!
//! Deliberate difference: a block that holds items is never mined, so its items are never lost; the layer stops
//! there instead (the original mines it and offers the items on).

use super::carts;
use super::work_carts::Stock;
use mod_api::*;
use rail::bore::{self as rules, Act, Ahead, Drive, Head, Track};
use rail::work_carts::is_ballast;
use rekkit_hooks::{Game, Stack, machine};
use serde::{Deserialize, Serialize};

#[allow(dead_code)] // rc-carts names the kind in cart_kinds.rs.
pub const ITEM: &str = "rustyrails:tunnel_bore";
/// A stack's most items (`Item.getItemStackLimit` for plain items).
const STACK: u32 = 64;

/// What the bore keeps: its 25 slots, its steps, its fuel counter and head wear.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bore {
    pub slots: Vec<Option<Stock>>,
    pub drive: Drive,
    /// The fuel counter (`fuel` in the original): ticks of burning left.
    pub fuel: u32,
    /// Whether the bore moved on the last tick (`isMoving`, which `h()` reads for the creatures in front).
    pub moving: bool,
    pub update: u64,
    /// Uses of the head, and the head item they are for (a new head starts at zero).
    pub wear: u32,
    pub wear_item: String,
    /// The head item the picture was last drawn for ("" for none); None until the first draw.
    pub drawn: Option<String>,
}

static BORE: AttachmentType<Bore> = AttachmentType {
    namespace: "rustyrails",
    name: "tunnel_bore",
    default: Bore::default,
    codec: Some(AttachmentCodec {
        encode: |bore| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, bore);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

fn held(host: &mut dyn ServerHost, cart: EntityRef) -> Bore {
    BORE.get_existing(host, Holder::Entity(cart.id()))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Changes the bore's state; nothing is saved if it stays the same.
fn change<R>(host: &mut dyn ServerHost, cart: EntityRef, f: impl FnOnce(&mut Bore) -> R) -> R {
    let before = held(host, cart);
    let mut after = before.clone();
    let out = f(&mut after);
    if after != before {
        let holder = Holder::Entity(cart.id());
        let kept = if after == Bore::default() {
            BORE.remove(host, holder).map(|_| ())
        } else {
            BORE.set(host, holder, after).map(|_| ())
        };
        if let Err(error) = kept {
            log::error!("a tunnel bore's state was not saved: {error:?}");
        }
    }
    out
}

/// The stack in bore slot `n`, for the menu.
#[allow(dead_code)] // rc-carts' menu reads it.
pub fn slot(host: &mut dyn ServerHost, cart: EntityRef, n: usize) -> Option<Stock> {
    held(host, cart).slots.get(n).cloned().flatten()
}

/// Sets bore slot `n` (None or a zero count empties it), for the menu.
#[allow(dead_code)] // rc-carts' menu writes it.
pub fn set_slot(host: &mut dyn ServerHost, cart: EntityRef, n: usize, value: Option<Stock>) {
    change(host, cart, |bore| {
        bore.slots.resize(rules::SLOTS, None);
        if let Some(cell) = bore.slots.get_mut(n) {
            *cell = value.filter(|s| s.count > 0);
        }
    });
}

/// The carts linked to this one, as entities that are still in the world.
fn linked(host: &mut dyn ServerHost, cart: EntityRef) -> Vec<EntityRef> {
    carts::data(host, cart)
        .links
        .0
        .into_iter()
        .flatten()
        .filter_map(|uuid| host.entity_by_uuid(EntityUuid(uuid)))
        .collect()
}

/// The original's `mineableBlocks` ids (`EntityTunnelBore` lines 53-108), as today's block names. The ids and
/// their Java fields are in planning/mods/rustyrails.parts/carts.md, "Bore mineable ids".
const MINEABLE: &[&str] = &[
    "minecraft:stone",
    "minecraft:granite",
    "minecraft:polished_granite",
    "minecraft:diorite",
    "minecraft:polished_diorite",
    "minecraft:andesite",
    "minecraft:polished_andesite",
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:cobblestone",
    "minecraft:oak_sapling",
    "minecraft:spruce_sapling",
    "minecraft:birch_sapling",
    "minecraft:jungle_sapling",
    "minecraft:sand",
    "minecraft:gravel",
    "minecraft:gold_ore",
    "minecraft:iron_ore",
    "minecraft:coal_ore",
    "minecraft:oak_log",
    "minecraft:spruce_log",
    "minecraft:birch_log",
    "minecraft:jungle_log",
    "minecraft:oak_leaves",
    "minecraft:spruce_leaves",
    "minecraft:birch_leaves",
    "minecraft:jungle_leaves",
    "minecraft:lapis_ore",
    "minecraft:sandstone",
    "minecraft:chiseled_sandstone",
    "minecraft:smooth_sandstone",
    "minecraft:cobweb",
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:dead_bush",
    "minecraft:dandelion",
    "minecraft:poppy",
    "minecraft:blue_orchid",
    "minecraft:allium",
    "minecraft:azure_bluet",
    "minecraft:red_tulip",
    "minecraft:orange_tulip",
    "minecraft:white_tulip",
    "minecraft:pink_tulip",
    "minecraft:oxeye_daisy",
    "minecraft:brown_mushroom",
    "minecraft:red_mushroom",
    "minecraft:mossy_cobblestone",
    "minecraft:obsidian",
    "minecraft:torch",
    "minecraft:fire",
    "minecraft:diamond_ore",
    "minecraft:wheat",
    "minecraft:farmland",
    "minecraft:redstone_ore",
    "minecraft:snow",
    "minecraft:ice",
    "minecraft:snow_block",
    "minecraft:cactus",
    "minecraft:clay",
    "minecraft:sugar_cane",
    "minecraft:pumpkin",
    "minecraft:netherrack",
    "minecraft:soul_sand",
    "minecraft:glowstone",
    "minecraft:brown_mushroom_block",
    "minecraft:red_mushroom_block",
    "minecraft:melon",
    "minecraft:pumpkin_stem",
    "minecraft:attached_pumpkin_stem",
    "minecraft:melon_stem",
    "minecraft:attached_melon_stem",
    "minecraft:vine",
    "minecraft:mycelium",
    "minecraft:lily_pad",
    "minecraft:nether_wart",
    "minecraft:end_stone",
    "minecraft:cocoa",
    "minecraft:emerald_ore",
    "minecraft:carrots",
    "minecraft:potatoes",
];

fn air(name: &str) -> bool {
    matches!(
        name,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

fn replaceable(game: &Game, pos: [i32; 3]) -> bool {
    game.level
        .block_state(&*game.host, pos)
        .and_then(|state| game.host.block_states().replaceable(state))
        == Some(true)
}

/// Open for a rail or the bore: air, or a block the game lets a placed block replace (`replaceableBlocks`).
fn open(game: &Game, pos: [i32; 3]) -> bool {
    air(&game.native_block(pos)) || replaceable(game, pos)
}

/// Solid on top, for ballast and a rail's support (`isBlockSolidOnSide` UP).
fn solid(game: &Game, pos: [i32; 3]) -> bool {
    game.level
        .block_face_sturdy(&*game.host, pos, BlockFace::Up, SupportType::Full)
        == Some(true)
}

fn is_track(name: &str) -> bool {
    super::cart_kinds::is_rail(name)
}

/// The bore's own track here: a rail shaped for its direction.
fn own_track(game: &Game, pos: [i32; 3], along_x: bool) -> bool {
    is_track(&game.native_block(pos))
        && game.native_block_property(pos, "shape").as_deref() == Some(rules::shape(along_x))
}

fn in_tag(game: &Game, pos: [i32; 3], tag: &str) -> bool {
    game.level
        .block(&*game.host, pos)
        .and_then(|key| game.host.block_in_tag(key, tag))
        .unwrap_or(false)
}

/// The harvest level a block needs, from the vanilla tier tags (`getBlockHarvestLevel` in the original). A block no
/// tier tag names needs 0: any head takes it, as the original does for a block with no tool class.
fn harvest_level(game: &Game, pos: [i32; 3]) -> u8 {
    [
        ("minecraft:needs_diamond_tool", 3),
        ("minecraft:needs_iron_tool", 2),
        ("minecraft:needs_stone_tool", 1),
    ]
    .into_iter()
    .find(|(tag, _)| in_tag(game, pos, tag))
    .map_or(0, |(_, level)| level)
}

/// `canMineBlock`: not unbreakable, in the mineable list, and the head's level reaches the block's (`canHeadHarvestBlock`).
fn can_mine(game: &Game, pos: [i32; 3], head: Option<Head>) -> bool {
    let (Some(state), Some(head)) = (game.level.block_state(&*game.host, pos), head) else {
        return false;
    };
    let name = game.native_block(pos);
    game.host
        .block_states()
        .destroy_speed(state)
        .is_some_and(|speed| speed >= 0.0)
        && MINEABLE.contains(&name.as_str())
        && head.level() >= harvest_level(game, pos)
}

/// The pickaxe of a block's tier. `destroy_block` judges the drops by it, so the right tool gives the drops.
fn drop_tool(game: &Game, pos: [i32; 3]) -> Option<ItemStack> {
    let tool = match harvest_level(game, pos) {
        3 => "minecraft:diamond_pickaxe",
        2 => "minecraft:iron_pickaxe",
        1 => "minecraft:stone_pickaxe",
        _ => "minecraft:iron_pickaxe",
    };
    game.engine(&Stack {
        item: tool.into(),
        count: 1,
        damage: 0,
        extra: None,
    })
}

/// `getBlockHardness`: 0 for air, the bore's track and torches; 15 for obsidian; 0.1 for what the bore cannot mine.
fn block_hardness(game: &Game, pos: [i32; 3], along_x: bool, head: Option<Head>) -> f32 {
    let name = game.native_block(pos);
    if air(&name) || own_track(game, pos, along_x) || name == "minecraft:torch" {
        return 0.0;
    }
    if name == "minecraft:obsidian" {
        return 15.0;
    }
    if !can_mine(game, pos, head) {
        return 0.1;
    }
    game.level
        .block_state(&*game.host, pos)
        .and_then(|state| game.host.block_states().destroy_speed(state))
        .map_or(0.1, |speed| speed.max(0.1))
}

/// Whether a block holds items in any side's inventory. Such a block is never mined (a deliberate difference).
fn holds_items(game: &mut Game, at: [i32; 3]) -> bool {
    [
        Direction::Up,
        Direction::Down,
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ]
    .into_iter()
    .any(|side| {
        game.native_container_slots(at, side)
            .is_some_and(|slots| slots.iter().any(|slot| slot.stack.is_some()))
    })
}

/// Whether a stack in a slot is burnable fuel, and its burn time.
fn burn_time(game: &Game, item: &str) -> u32 {
    game.key(item)
        .and_then(|key| game.host.item_burn_time(key))
        .map_or(0, |time| time.max(0) as u32)
}

/// The item ids the bore's groups take from linked carts.
#[derive(Clone, Copy)]
enum Group {
    Fuel,
    Ballast,
    Rails,
}

impl Group {
    fn range(self) -> std::ops::Range<usize> {
        match self {
            Group::Fuel => rules::FUEL,
            Group::Ballast => rules::BALLAST,
            Group::Rails => rules::RAILS,
        }
    }

    fn takes(self, game: &Game, item: &str) -> bool {
        match self {
            Group::Fuel => burn_time(game, item) > 0,
            Group::Ballast => is_ballast(item),
            Group::Rails => {
                item == "minecraft:rail"
                    || (item.starts_with("rustyrails:") && item.ends_with("_track"))
            }
        }
    }
}

/// Puts `count` of an item into a range of bore slots, merging into its stacks. Returns what did not fit.
fn put(
    slots: &mut [Option<Stock>],
    range: std::ops::Range<usize>,
    item: &str,
    mut count: u32,
) -> u32 {
    for cell in slots[range.clone()].iter_mut() {
        if count == 0 {
            break;
        }
        if let Some(stock) = cell.as_mut().filter(|s| s.item == item && s.count < STACK) {
            let room = (STACK - stock.count).min(count);
            stock.count += room;
            count -= room;
        }
    }
    for cell in slots[range].iter_mut() {
        if count == 0 {
            break;
        }
        if cell.is_none() {
            let here = count.min(STACK);
            *cell = Some(Stock {
                item: item.to_owned(),
                count: here,
            });
            count -= here;
        }
    }
    count
}

/// Takes one item of a group from the linked carts' inventories.
fn take(game: &mut Game, cars: &[EntityRef], group: Group) -> Option<String> {
    for car in cars {
        let Some(items) = car.capability(game.host, &ENTITY_ITEMS, ()) else {
            continue;
        };
        for slot in 0..items.size(game.host) {
            let count = items.amount(game.host, slot);
            let Some(resource) = items.resource(game.host, slot).filter(|_| count > 0) else {
                continue;
            };
            let Some(made) = resource.to_stack(count) else {
                continue;
            };
            let item = game.stack(&made).item;
            if !group.takes(game, &item) {
                continue;
            }
            let took = game.host.transaction(|host, tx| {
                if items.extract(host, tx, slot, &resource, 1) == 1 {
                    Ok(())
                } else {
                    Err(())
                }
            });
            if took.is_ok() {
                return Some(item);
            }
        }
    }
    None
}

/// Puts a stack into a linked cart's inventory. Returns what did not fit (the whole stack when no cart takes it).
fn offer(game: &mut Game, cars: &[EntityRef], stack: &Stack) -> Option<Stack> {
    let Some(made) = game.engine(stack) else {
        return Some(stack.clone());
    };
    let n = made.count();
    for car in cars {
        let Some(items) = car.capability(game.host, &ENTITY_ITEMS, ()) else {
            continue;
        };
        for slot in 0..items.size(game.host) {
            let put = game.host.transaction(|host, tx| {
                if items.insert(host, tx, slot, &ItemResource::of(&made), n) == n {
                    Ok(())
                } else {
                    Err(())
                }
            });
            if put.is_ok() {
                return None;
            }
        }
    }
    Some(stack.clone())
}

/// Stocks each group's first empty slot from the linked carts, one item a tick.
fn stock(game: &mut Game, cars: &[EntityRef], bore: &mut Bore) {
    for group in [Group::Fuel, Group::Ballast, Group::Rails] {
        let range = group.range();
        let empty = bore.slots[range.clone()].iter().any(Option::is_none);
        if !empty || cars.is_empty() {
            continue;
        }
        let Some(item) = take(game, cars, group) else {
            continue;
        };
        if put(&mut bore.slots, range, &item, 1) != 0 {
            log::error!("a tunnel bore stock slot lost an item");
        }
    }
}

/// Burns one fuel item from the fuel slots when the counter is down (`addFuel`).
fn refuel(game: &Game, bore: &mut Bore) {
    if !rules::out_of_fuel(bore.fuel) {
        return;
    }
    for cell in bore.slots[rules::FUEL].iter_mut() {
        let Some(stock) = cell.as_mut() else {
            continue;
        };
        let burn = burn_time(game, &stock.item);
        if burn == 0 {
            continue;
        }
        bore.fuel += burn;
        stock.count -= 1;
        if stock.count == 0 {
            *cell = None;
        }
        return;
    }
}

/// The head in slot 0, its wear reset when it is a different head from the last one.
fn head(bore: &mut Bore) -> Option<Head> {
    let stock = bore.slots[rules::HEAD].as_ref()?;
    let head = Head::from_item(&stock.item)?;
    if bore.wear_item != stock.item {
        bore.wear_item = stock.item.clone();
        bore.wear = 0;
    }
    Some(head)
}

/// Mines one block of the layer (`mineBlock`): false when it cannot be mined, which fails the layer.
fn mine(
    game: &mut Game,
    cars: &[EntityRef],
    bore: &mut Bore,
    pos: [i32; 3],
    along_x: bool,
) -> bool {
    let name = game.native_block(pos);
    if air(&name) || own_track(game, pos, along_x) || name == "minecraft:torch" {
        return true;
    }
    let Some(kit) = head(bore) else {
        return false;
    };
    if holds_items(game, pos) || !can_mine(game, pos, Some(kit)) {
        return false;
    }
    let Some(tool) = drop_tool(game, pos) else {
        return false;
    };
    let dropped = match game
        .level
        .destroy_block(game.host, pos, true, Some(&tool), true)
    {
        Ok(drops) => drops.unwrap_or_default(),
        Err(error) => {
            log::error!("a tunnel bore could not dig at {pos:?}: {error:?}");
            return false;
        }
    };
    for drop in dropped {
        let mut rest = game.stack(&drop);
        if burn_time(game, &rest.item) > 0 {
            rest.count = put(&mut bore.slots, rules::FUEL, &rest.item, rest.count);
        }
        if rest.count > 0 && is_ballast(&rest.item) {
            rest.count = put(&mut bore.slots, rules::BALLAST, &rest.item, rest.count);
        }
        if rest.count == 0 {
            continue;
        }
        if let Some(left) = offer(game, cars, &rest) {
            game.pop_resource(pos, left);
        }
    }
    bore.wear += 1;
    let wear = bore.wear;
    if head(bore).is_some_and(|head| rules::worn_out(wear, head)) {
        bore.slots[rules::HEAD] = None;
        bore.wear = 0;
    }
    true
}

/// Digs the layer (`boreLayer`): three columns of three rows, the centre first. The first block that cannot be
/// mined stops the rest, as in the original; the ones before it stay mined.
fn dig(game: &mut Game, cars: &[EntityRef], bore: &mut Bore, at: [i32; 3], along_x: bool) -> bool {
    let mut clear_so_far = true;
    for [x, z] in rules::columns(at[0], at[2], along_x) {
        for y in at[1]..at[1] + 3 {
            if clear_so_far {
                clear_so_far = mine(game, cars, bore, [x, y, z], along_x);
            }
        }
    }
    clear_so_far
}

/// Lava in the tunnel ahead: the box along the track, four high (`checkForLava`).
fn lava(game: &Game, at: [i32; 3], along_x: bool) -> bool {
    let (xs, zs) = if along_x { (1, 2) } else { (2, 1) };
    for y in at[1]..at[1] + 4 {
        for x in at[0] - xs..=at[0] + xs {
            for z in at[2] - zs..=at[2] + zs {
                if game.native_block([x, y, z]) == "minecraft:lava" {
                    return true;
                }
            }
        }
    }
    false
}

/// Places a ballast block under the rail (`placeBallast`) where a solid block lies within nine below.
fn ballast(game: &mut Game, bore: &mut Bore, at: [i32; 3]) -> bool {
    if solid(game, at) {
        return false;
    }
    let Some(cell) = bore.slots[rules::BALLAST]
        .iter()
        .flatten()
        .find(|s| is_ballast(&s.item))
        .cloned()
    else {
        return false;
    };
    let supported = (at[1] - 9..at[1])
        .rev()
        .any(|y| solid(game, [at[0], y, at[2]]));
    if !supported {
        return false;
    }
    take_slot(&mut bore.slots[rules::BALLAST], &cell.item);
    game.set_block(at, &cell.item)
}

/// Takes one of an item out of a range of slots.
fn take_slot(slots: &mut [Option<Stock>], item: &str) {
    let Some(cell) = slots
        .iter_mut()
        .find(|c| c.as_ref().is_some_and(|s| s.item == item))
    else {
        return;
    };
    if let Some(stock) = cell.as_mut() {
        stock.count -= 1;
        if stock.count == 0 {
            *cell = None;
        }
    }
}

/// Lays a rail on open ground over solid ground, from the rail slots, shaped for the bore (`placeTrack`).
fn rail(game: &mut Game, bore: &mut Bore, at: [i32; 3], along_x: bool) -> bool {
    if !open(game, at) || !solid(game, [at[0], at[1] - 1, at[2]]) {
        return false;
    }
    let Some(cell) = bore.slots[rules::RAILS].iter().flatten().next().cloned() else {
        return false;
    };
    if !game.set_block(at, &cell.item) {
        return false;
    }
    game.native_set_block_property(at, "shape", rules::shape(along_x));
    take_slot(&mut bore.slots[rules::RAILS], &cell.item);
    true
}

/// The block `offset` tiles ahead of the bore, as x and z.
fn spot(at: [f64; 2], yaw: f32, offset: f64) -> [i32; 2] {
    let [x, z] = rules::ahead(at, yaw, offset);
    [x.floor() as i32, z.floor() as i32]
}

/// What the steps see ahead of the bore this tick (`placeBallast`, the track and the layer checks).
fn look(game: &Game, at: [f64; 2], yaw: f32, y: i32, head: Option<Head>) -> Ahead {
    let along_x = rules::along_x(yaw);
    let [bx, bz] = spot(at, yaw, 1.5);
    let [tx, tz] = spot(at, yaw, 0.8);
    let [lx, lz] = spot(at, yaw, 3.3);
    let track = if is_track(&game.native_block([tx, y, tz])) {
        Track::Rail {
            turn: !own_track(game, [tx, y, tz], along_x),
        }
    } else if open(game, [tx, y, tz]) {
        Track::Open
    } else {
        Track::Blocked
    };
    let layer_hardness: f32 = rules::columns(lx, lz, along_x)
        .into_iter()
        .flat_map(|[x, z]| (y..y + 3).map(move |yy| [x, yy, z]))
        .map(|pos| block_hardness(game, pos, along_x, head))
        .sum();
    Ahead {
        support_below: solid(game, [bx, y - 1, bz]),
        track,
        lava: lava(game, [lx, y, lz], along_x),
        layer_delay: rules::layer_delay(layer_hardness, head.unwrap_or(Head::Iron)),
    }
}

/// One tick of the bore (`EntityTunnelBore#j_`): the reset, fuel and stock, the three steps, the creatures in
/// front, and the velocity. Called from `cart_kinds::before_tick` for `ITEM`.
#[allow(dead_code)] // rc-carts' before_tick calls it.
pub fn tick(host: &mut dyn ServerHost, cart: EntityRef, dimension: &str) {
    let (Some(level), Some(at)) = (host.level(dimension), cart.position(&*host)) else {
        return;
    };
    let yaw = cart.rotation(&*host).map_or(0.0, |r| r[0]);
    let vy = cart.velocity(&*host).map_or(0.0, |v| v[1]);
    let mut bore = held(host, cart);
    bore.slots.resize(rules::SLOTS, None);
    let before = bore.clone();
    let cars = linked(host, cart);
    let mut game = Game::at(host, level);
    let centre = [at[0], at[2]];
    let y = at[1].floor() as i32;
    let along_x = rules::along_x(yaw);

    bore.update += 1;
    if bore.update.is_multiple_of(rules::RESET_TICKS) {
        bore.drive.active = false;
        bore.moving = false;
    }
    if bore.drive.active {
        bore.fuel = rules::spend(bore.fuel);
    }
    refuel(&game, &mut bore);
    stock(&mut game, &cars, &mut bore);

    if bore.fuel > 0 && bore.drive.delay == 0 {
        let head_now = head(&mut bore);
        let ahead = look(&game, centre, yaw, y, head_now);
        let act = bore.drive.steps(ahead);
        let [bx, bz] = spot(centre, yaw, 1.5);
        let [tx, tz] = spot(centre, yaw, 0.8);
        let [lx, lz] = spot(centre, yaw, 3.3);
        let ok = match act {
            Act::None => true,
            Act::PlaceBallast => ballast(&mut game, &mut bore, [bx, y - 1, bz]),
            Act::PlaceRail => rail(&mut game, &mut bore, [tx, y, tz], along_x),
            Act::TurnRail => {
                game.native_set_block_property([tx, y, tz], "shape", rules::shape(along_x));
                true
            }
            Act::DigLayer => dig(&mut game, &cars, &mut bore, [lx, y, lz], along_x),
        };
        bore.drive.report(act, ok);
    }

    // Creatures in front, hit while the bore moved last tick (`h()`), in a box 2 high.
    if bore.moving {
        let [x, z] = rules::ahead(centre, yaw, 3.3);
        let min = [x - rules::CREATURE_REACH, at[1], z - rules::CREATURE_REACH];
        let max = [
            x + rules::CREATURE_REACH,
            at[1] + 2.0,
            z + rules::CREATURE_REACH,
        ];
        if let Some(entities) = game.level.entities_in(&*game.host, min, max) {
            for entity in entities {
                if game.host.living(entity).is_some() {
                    let roll = game
                        .level
                        .with_random(game.host, |random| random.next_int_bound(5))
                        .and_then(Result::ok)
                        .unwrap_or(0);
                    let _ = entity.hurt(
                        game.host,
                        &format!("rustyrails:bore_{}", roll + 1),
                        rules::CREATURE_DAMAGE,
                        None,
                        None,
                    );
                }
            }
        }
    }

    bore.moving = bore.drive.moving(bore.fuel);
    bore.drive.count_down();
    let [vx, vz] = rules::velocity(bore.moving, yaw);
    drop(game);
    // The picture follows the head: a worn-out or newly placed head, or a bare body, is drawn here.
    let head = bore.slots[rules::HEAD]
        .as_ref()
        .map(|stock| stock.item.clone())
        .unwrap_or_default();
    let redraw = bore.drawn.as_deref() != Some(head.as_str());
    bore.drawn = Some(head);
    if bore != before {
        change(host, cart, |saved| *saved = bore);
    }
    if redraw {
        super::cart_menus::sync_bore_display(host, cart);
    }
    let _ = cart.set_velocity(host, [vx, vy, vz]);
}
