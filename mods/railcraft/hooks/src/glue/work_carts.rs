//! The track relayer and undercutter carts on the engine. The rules in `rail::work_carts` decide; this file reads the
//! track and the blocks beside it, takes stock from linked carts, and writes back only what changed. Called from
//! `cart_kinds::before_tick` for the two kinds below.

use super::carts;
use mod_api::*;
use rail::work_carts as rules;
use rekkit_hooks::{Game, Stack, machine};
use serde::{Deserialize, Serialize};

pub const RELAYER_ITEM: &str = "railcraft:track_relayer_cart";
pub const UNDERCUTTER_ITEM: &str = "railcraft:undercutter_cart";
const RELAYER_SHOWN: &str = "railcraft:cart_track_relayer";
const UNDERCUTTER_SHOWN: &str = "railcraft:cart_undercutter";

/// A stack in a work cart's own stock.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stock {
    pub item: String,
    pub count: u32,
}

/// What a relayer or undercutter keeps: its pattern (phantom item names) and its stock.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Work {
    pub pattern: Vec<Option<String>>,
    pub stock: Vec<Option<Stock>>,
    /// Ticks the light stays on.
    pub blink: u32,
    /// The light as the display block shows it.
    pub lit: bool,
}

static WORK: AttachmentType<Work> = AttachmentType {
    namespace: "railcraft",
    name: "work_cart",
    default: Work::default,
    codec: Some(AttachmentCodec {
        encode: |work| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, work);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

/// Pattern and stock slot counts: (pattern, stock). None for other kinds.
pub fn slots(item: &str) -> Option<(usize, usize)> {
    match item {
        RELAYER_ITEM => Some((rules::RELAYER_PATTERN, rules::RELAYER_STOCK)),
        UNDERCUTTER_ITEM => Some((rules::UNDERCUTTER_PATTERN, rules::UNDERCUTTER_STOCK)),
        _ => None,
    }
}

fn held(host: &mut dyn ServerHost, cart: EntityRef) -> Work {
    WORK.get_existing(host, Holder::Entity(cart.id()))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Changes a cart's pattern and stock; nothing is saved if they stay the same.
fn change<R>(host: &mut dyn ServerHost, cart: EntityRef, f: impl FnOnce(&mut Work) -> R) -> R {
    let before = held(host, cart);
    let mut after = before.clone();
    let out = f(&mut after);
    if after != before {
        let holder = Holder::Entity(cart.id());
        let kept = if after == Work::default() {
            WORK.remove(host, holder).map(|_| ())
        } else {
            WORK.set(host, holder, after).map(|_| ())
        };
        if let Err(error) = kept {
            log::error!("a work cart's pattern was not saved: {error:?}");
        }
    }
    out
}

/// The pattern item in slot `n`, for the menu.
pub(super) fn pattern(host: &mut dyn ServerHost, cart: EntityRef, n: usize) -> Option<String> {
    held(host, cart).pattern.get(n).cloned().flatten()
}

/// Whether pattern slot `n` takes `item`: a relayer's slots are `SlotTrackFilter`, an undercutter's 0-3 are
/// `SlotBlockFilter` (any block item), its 4 and 5 `SlotUndercutterFilter` (`isValidBallast`).
fn pattern_takes(host: &mut dyn ServerHost, relayer: bool, n: usize, item: &str) -> bool {
    if relayer {
        return rules::track_block(item).is_some();
    }
    let Some(game) = Game::new(host) else {
        return false;
    };
    let (block_item, opaque) = block_item_opaque(&game, item);
    if n < 4 {
        block_item
    } else {
        rules::valid_ballast(
            item == rules::BEDROCK,
            block_item,
            opaque,
            rules::is_post(item),
        )
    }
}

/// A click on pattern slot `n` (phantom, as `RailcraftContainer.fillPhantomSlot` and `adjustPhantomSlot`): a held
/// item the slot's filter takes fills it; an empty hand's left click clears it.
pub(super) fn pattern_click(
    host: &mut dyn ServerHost,
    cart: EntityRef,
    n: usize,
    held_stack: Option<&Stack>,
    right: bool,
) {
    let Some((size, _)) = cart_kind_slots(host, cart) else {
        return;
    };
    let relayer = super::cart_kinds::kind(host, cart).is_some_and(|item| item == RELAYER_ITEM);
    let accepted = match held_stack {
        Some(held) => pattern_takes(host, relayer, n, &held.item),
        None => false,
    };
    change(host, cart, |work| {
        work.pattern.resize(size, None);
        let Some(cell) = work.pattern.get_mut(n) else {
            return;
        };
        match held_stack {
            Some(held) if accepted => {
                if cell.as_deref() == Some(held.item.as_str()) {
                    if !right {
                        *cell = None;
                    }
                } else {
                    *cell = Some(held.item.clone());
                }
            }
            Some(_) => {}
            None => {
                if !right {
                    *cell = None;
                }
            }
        }
    });
}

/// The stock in slot `n`, for the menu.
pub(super) fn stock(host: &mut dyn ServerHost, cart: EntityRef, n: usize) -> Option<Stock> {
    held(host, cart).stock.get(n).cloned().flatten()
}

/// Sets stock slot `n` (None or a zero count empties it), for the menu.
pub(super) fn set_stock(
    host: &mut dyn ServerHost,
    cart: EntityRef,
    n: usize,
    value: Option<Stock>,
) {
    let Some((_, size)) = cart_kind_slots(host, cart) else {
        return;
    };
    change(host, cart, |work| {
        work.stock.resize(size, None);
        if let Some(cell) = work.stock.get_mut(n) {
            *cell = value.filter(|s| s.count > 0);
        }
    });
}

fn cart_kind_slots(host: &mut dyn ServerHost, cart: EntityRef) -> Option<(usize, usize)> {
    slots(super::cart_kinds::kind(host, cart)?)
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

/// Takes one item of `wanted` from a linked cart's inventory.
fn take_one(game: &mut Game, cars: &[EntityRef], wanted: &str) -> Option<Stack> {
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
            let mut stack = game.stack(&made);
            if stack.item != wanted {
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
                stack.count = 1;
                return Some(stack);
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

/// Hands drops to the linked carts, and drops on the ground what they cannot take.
fn release(game: &mut Game, cars: &[EntityRef], at: [i32; 3], drops: Vec<Stack>) {
    for drop in drops {
        if let Some(left) = offer(game, cars, &drop) {
            game.pop_resource(at, left);
        }
    }
}

/// Whether a block holds items in any side's inventory. Such a block is never cut, so its items are never lost.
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

/// Tops up an empty stock slot from the linked carts, for the item the pattern slot `accepts`.
fn fill(game: &mut Game, cars: &[EntityRef], work: &mut Work, accepts: usize, stock_slot: usize) {
    if work.stock[stock_slot].is_some() {
        return;
    }
    let Some(want) = work.pattern[accepts].clone() else {
        return;
    };
    if let Some(stack) = take_one(game, cars, &want) {
        work.stock[stock_slot] = Some(Stock {
            item: stack.item,
            count: 1,
        });
    }
}

/// Takes one item from a stock slot; an empty slot becomes None.
fn spend(work: &mut Work, stock_slot: usize) {
    if let Some(stock) = work.stock[stock_slot].as_mut() {
        stock.count = stock.count.saturating_sub(1);
    }
    if work.stock[stock_slot]
        .as_ref()
        .is_some_and(|s| s.count == 0)
    {
        work.stock[stock_slot] = None;
    }
}

/// Shows the cart's light: the shown block with `lit` set. Done only when the light changes.
fn show(host: &mut dyn ServerHost, cart: EntityRef, block: &str, lit: bool) {
    let mut name = Compound::default();
    name.insert("Name".into(), Tag::String(block.into()));
    let mut props = Compound::default();
    props.insert(
        "lit".into(),
        Tag::String(if lit { "true" } else { "false" }.into()),
    );
    name.insert("Properties".into(), Tag::Compound(props));
    let (Some(state), Some(minecart)) = (host.block_state_from_nbt(&name), host.minecart(cart))
    else {
        log::error!("a maintenance cart's light could not be shown: {block}");
        return;
    };
    minecart.set_custom_display_block(host, Some(state));
}

/// One cart's tick. `dimension` is the level the cart is in.
pub fn tick(host: &mut dyn ServerHost, cart: EntityRef, dimension: &str) {
    let Some(item) = super::cart_kinds::kind(host, cart) else {
        return;
    };
    let relayer = item == RELAYER_ITEM;
    let Some((pattern_size, stock_size)) = slots(item) else {
        return;
    };
    let (Some(level), Some(at)) = (host.level(dimension), cart.position(&*host)) else {
        return;
    };
    let before = held(host, cart);
    let mut work = before.clone();
    work.pattern.resize(pattern_size, None);
    work.stock.resize(stock_size, None);
    work.blink = work.blink.saturating_sub(1);

    // Speed cap: a maintenance cart never goes faster than the cap on its own (MaintanceCartBase).
    if let Some([vx, vy, vz]) = cart.velocity(&*host) {
        // Its drag is 0.9 a tick (`MaintanceCartBase#getDrag`); the engine already took an empty cart's 0.96.
        let flat = vx.hypot(vz);
        if flat > 0.0 {
            let k = (0.9 / 0.96_f64).min(rules::SPEED_CAP / flat);
            let _ = cart.set_velocity(host, [vx * k, vy, vz * k]);
        }
    }

    let cars = linked(host, cart);
    let mut game = Game::at(host, level);
    let cell = at.map(|v| v.floor() as i32);
    // A rail one block down is the track the cart is on (`alr.e_`).
    let mut track = cell;
    if super::cart_kinds::is_rail(&game.native_block([cell[0], cell[1] - 1, cell[2]])) {
        track[1] -= 1;
    }
    if super::cart_kinds::is_rail(&game.native_block(track)) {
        let changed = if relayer {
            relay(&mut game, &cars, &mut work, track)
        } else {
            undercut(&mut game, &cars, &mut work, track)
        };
        if changed {
            work.blink = rules::BLINK_TICKS;
        }
    }
    drop(game);
    let lit = work.blink > 0;
    if lit != work.lit {
        work.lit = lit;
        show(
            host,
            cart,
            if relayer {
                RELAYER_SHOWN
            } else {
                UNDERCUTTER_SHOWN
            },
            lit,
        );
    }
    if work != before {
        change(host, cart, |saved| *saved = work);
    }
}

/// The relayer: the track it is over becomes the stock track (`EntityCartTrackRelayer#replace`). The new track
/// replaces the old in one step, so a placement that fails changes nothing.
fn relay(game: &mut Game, cars: &[EntityRef], work: &mut Work, track: [i32; 3]) -> bool {
    fill(game, cars, work, 1, 0);
    let block = game.native_block(track);
    let wanted = work.pattern[0]
        .as_deref()
        .map(|p| rules::track_block(p).unwrap_or_else(|| p.to_string()));
    let stock_ok = work.stock[0].as_ref().is_some_and(|s| s.count > 0);
    if !rules::relay_matches(wanted.as_deref(), &block, stock_ok) {
        return false;
    }
    let Some(stock) = work.stock[0].clone() else {
        return false;
    };
    let Some(placed) = rules::track_block(&stock.item) else {
        return false;
    };
    let shape = game.native_block_property(track, "shape");
    let props: Vec<(&str, &str)> = shape
        .as_deref()
        .map(|s| vec![("shape", s)])
        .unwrap_or_default();
    let drops = game.block_drops(track);
    if !game.set_block_with(track, &placed, &props) {
        return false;
    }
    release(game, cars, track, drops);
    spend(work, 0);
    true
}

/// The undercutter: the blocks under the track and beside it at that height become its stock
/// (`EntityCartUndercutter#replaceWith`). Pattern 0 and 1 are under, 2 and 3 beside (both sides).
fn undercut(game: &mut Game, cars: &[EntityRef], work: &mut Work, track: [i32; 3]) -> bool {
    let [x, y, z] = track;
    let shape = game
        .native_block_property(track, "shape")
        .unwrap_or_default();
    let east_west = matches!(
        shape.as_str(),
        "east_west" | "ascending_east" | "ascending_west"
    );
    let north_south = matches!(
        shape.as_str(),
        "north_south" | "ascending_north" | "ascending_south"
    );
    let under = y - 1;
    fill(game, cars, work, 4, rules::STOCK_UNDER);
    fill(game, cars, work, 5, rules::STOCK_SIDE);
    let mut changed = cut(game, cars, work, [x, under, z], 0, rules::STOCK_UNDER);
    changed |= cut(game, cars, work, [x, under, z], 1, rules::STOCK_UNDER);
    if let Some(sides) = rules::side_offsets(east_west, north_south) {
        for (slot, [dx, dz]) in [2usize, 3].into_iter().zip(sides) {
            changed |= cut(
                game,
                cars,
                work,
                [x + dx, under, z + dz],
                slot,
                rules::STOCK_SIDE,
            );
        }
    }
    changed
}

/// Whether the block at `at` is solid to the engine (`is_solid_render`), as the tracks read it.
fn solid(game: &Game, at: [i32; 3]) -> bool {
    let state = game.level.block_state(&*game.host, at);
    state.and_then(|state| game.host.block_states().is_solid_render(state)) == Some(true)
}

/// Whether `item` is a block item (`ItemBlock`) and whether the block it places is opaque: its default state is
/// solid to the engine (`isOpaqueCube`).
fn block_item_opaque(game: &Game, item: &str) -> (bool, bool) {
    let block = game.key(item).and_then(|key| game.host.item_block(key));
    let opaque = block
        .and_then(|block| game.host.block_state_default(block))
        .and_then(|state| game.host.block_states().is_solid_render(state))
        == Some(true);
    (block.is_some(), opaque)
}

/// Replaces one block with the stock in `stock_slot` when the pattern in `exist_slot` asks for it.
fn cut(
    game: &mut Game,
    cars: &[EntityRef],
    work: &mut Work,
    at: [i32; 3],
    exist_slot: usize,
    stock_slot: usize,
) -> bool {
    let Some(exist) = work.pattern[exist_slot].clone() else {
        return false;
    };
    let Some(stock) = work.stock[stock_slot].clone() else {
        return false;
    };
    let current = game.native_block(at);
    let below_at = [at[0], at[1] - 1, at[2]];
    let below = game.native_block(below_at);
    let ballast_ok = rules::ballast_fits(
        rules::is_ballast(&stock.item),
        &below,
        solid(game, below_at),
    );
    let (block_item, opaque) = block_item_opaque(game, &stock.item);
    let stock_valid = rules::valid_ballast(
        stock.item == rules::BEDROCK,
        block_item,
        opaque,
        rules::is_post(&stock.item),
    );
    if !rules::undercut_replaces(Some(&exist), &current, stock_valid, ballast_ok) {
        return false;
    }
    // Bedrock and barriers are not cut, and a block that holds items is not cut: its items stay put.
    // Java cuts both; this is a deliberate difference.
    if matches!(current.as_str(), "minecraft:bedrock" | "minecraft:barrier")
        || holds_items(game, at)
    {
        return false;
    }
    let drops = game.block_drops(at);
    if !game.set_block(at, &stock.item) {
        return false;
    }
    release(game, cars, at, drops);
    spend(work, stock_slot);
    true
}
