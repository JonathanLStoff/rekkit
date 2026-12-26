//! The gem of eternal density and the void ring. Each keeps its stored EMC in the charged state's
//! fuel field, which neither has a timer for. While off, the store is dumped into items; while on,
//! items in the inventory are condensed into the store. The void ring also pulls items with the
//! black hole band, teleports on release and removes a liquid on its right click.

use ee2::item::Item;
use ee2::{chest, emc};
use mod_api::*;
use rekkit_hooks::Game;

use super::charged::{self, Held, Tool};
use super::passive::Band;
use super::{condenser, kit};

const SLOTS: usize = 36;
const GEM: &str = "equivalent_rust_2:gem_of_eternal_density";
const VOID_RING: &str = "equivalent_rust_2:void_ring";
const AIR: &str = "minecraft:air";
const WATER: &str = "minecraft:water";
const LAVA: &str = "minecraft:lava";
const OAK_LOG: &str = "minecraft:oak_log";
const OAK_PLANKS: &str = "minecraft:oak_planks";
const COBBLE: &str = "minecraft:cobblestone";
const RED: &str = "equivalent_rust_2:red_matter";
const DARK: &str = "equivalent_rust_2:dark_matter";
const DIAMOND: &str = "minecraft:diamond";
const GOLD: &str = "minecraft:gold_ingot";
const IRON: &str = "minecraft:iron_ingot";
/// The order dumpContents pays out in.
const DUMP: [&str; 6] = [RED, DARK, DIAMOND, GOLD, IRON, COBBLE];
/// The products by the target's EMC: the first whose EMC is above the target's.
const TIERS: [&str; 5] = [IRON, GOLD, DIAMOND, DARK, RED];
const TELEPORT_REACH: f64 = 150.0;
const DISINTEGRATE_REACH: f64 = 5.0;

pub struct Density;

impl Tool for Density {
    fn passive(&self, game: &mut Game, held: &mut Held) {
        idle(game, held);
    }

    fn active(&self, game: &mut Game, held: &mut Held) {
        condense(game, held);
    }
}

/// The gem or void ring in a chest, a bag or a condenser: the last one in `slots[from..]` is on and
/// condenses what lies there (`ee2::chest::condense`).
pub(super) fn condense_in(game: &Game, slots: &mut [Option<Item>], from: usize) {
    let is_gem = |slot: &Option<Item>| {
        let id = slot.as_ref().map(Item::id);
        matches!(id, Some(VOID_RING | GEM))
    };
    let Some(at) = slots.iter().skip(from).rposition(is_gem) else {
        return;
    };
    let at = at + from;
    let Some(mut stack) = slots[at].as_ref().and_then(|gem| kit::made(game, gem)) else {
        return;
    };
    let Some(mut held) = charged::state_of(game, &stack) else {
        return;
    };
    let mut stored = held.state.fuel_remaining;
    let valid = |item: &Item| !condenser::tile_block(game, item.id());
    if !chest::condense(slots, from, &mut stored, &valid) {
        return;
    }
    held.state.active = true;
    held.state.fuel_remaining = stored;
    charged::save(game, &mut stack, &held);
    slots[at] = Some(kit::seen(game, &stack));
}

pub struct Void;

impl Tool for Void {
    fn passive(&self, game: &mut Game, held: &mut Held) {
        idle(game, held);
    }

    fn active(&self, game: &mut Game, held: &mut Held) {
        Band.active(game, held);
        condense(game, held);
    }

    fn release(&self, game: &mut Game, _held: &mut Held) {
        teleport(game);
    }
}

/// The right click in the air: one liquid in reach goes.
struct Disintegrate;

#[mod_api::horizon_part]
impl ItemPart for Disintegrate {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        disintegrate(&mut game).then_some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in ["void_ring", "black_hole_band"] {
        let item = r.item_key(&format!("equivalent_rust_2:{name}"));
        r.item_part(item, Disintegrate);
    }
}

/// The passive of both: while off, the store is dumped into items.
fn idle(game: &mut Game, held: &mut Held) {
    if !held.state.active {
        dump(game, held);
    }
}

fn dump(game: &mut Game, held: &mut Held) {
    for id in DUMP {
        let cost = emc::value(id);
        while cost > 0 && held.state.fuel_remaining >= cost && give_one(game, id) {
            held.state.fuel_remaining -= cost;
        }
    }
}

fn give_one(game: &mut Game, id: &str) -> bool {
    let Some(engine) = kit::made(game, &Item::new(id, 1)) else {
        return false;
    };
    let stack = game.stack(&engine);
    game.give_whole(&stack)
}

/// The product for a target worth `worth` EMC, if it is below one of the tiers.
fn product_of(worth: i32) -> Option<&'static str> {
    TIERS.into_iter().find(|&id| worth < emc::value(id))
}

/// `doCondense`: the product for the last target, then one of the inventory's cheapest valid items goes into the
/// store and is the target.
/// shortcut: once only a last stack of cobblestone is left the original eats that too, though it means to keep it.
fn condense(game: &mut Game, held: &mut Held) {
    if let Some(product) = product_of(held.state.target).filter(|_| held.state.target > 0) {
        let cost = emc::value(product);
        if held.state.fuel_remaining >= cost && give_one(game, product) {
            held.state.fuel_remaining -= cost;
        }
    }
    let Some((slot, worth)) = target(game) else {
        return;
    };
    held.state.target = worth;
    if take_one(game, slot) {
        held.state.fuel_remaining = held.state.fuel_remaining.saturating_add(worth);
    }
}

/// The inventory slot and EMC of the cheapest valid material.
fn target(game: &mut Game) -> Option<(usize, i32)> {
    let cobble = cobble_count(game);
    (0..SLOTS)
        .filter_map(|slot| {
            let item = read(game, slot)?;
            valid(&item, cobble).then(|| (slot, item.emc()))
        })
        .min_by_key(|&(_, worth)| worth)
}

/// shortcut: the tile-entity refusal and the block-list refusal of isValidMaterial are not ported, so any item with EMC is a target but red matter; upgrade when EE2's valid-material list is ported.
fn valid(item: &Item, cobble: u32) -> bool {
    let id = item.id();
    item.emc() != 0
        && !emc::is_fuel(id)
        && !matches!(id, OAK_LOG | OAK_PLANKS | RED)
        && (id != COBBLE || cobble > 64)
}

fn cobble_count(game: &mut Game) -> u32 {
    (0..SLOTS)
        .filter_map(|slot| game.slot(slot))
        .filter(|stack| stack.item == COBBLE)
        .map(|stack| stack.count)
        .sum()
}

fn read(game: &mut Game, slot: usize) -> Option<Item> {
    let stack = game.slot(slot)?;
    let engine = game.engine(&stack)?;
    Some(kit::seen(game, &engine))
}

fn take_one(game: &mut Game, slot: usize) -> bool {
    let Some(mut stack) = game.slot(slot) else {
        return false;
    };
    stack.count = stack.count.saturating_sub(1);
    game.set_slot(slot, (stack.count > 0).then_some(&stack));
    true
}

fn player(game: &Game) -> Option<PlayerRef> {
    game.host.player(game.player()?)
}

fn at(origin: [i32; 3], d: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| origin[i] + d[i])
}

fn is_air(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block(pos) == AIR
}

/// The first block the look ray meets within `reach`, still liquids included, with the cell the ray
/// came from.
fn look_hit(game: &Game, reach: f64) -> Option<([i32; 3], [i32; 3])> {
    let [eye, look] = game.sight()?;
    let to = std::array::from_fn(|k| eye[k] + look[k] * reach);
    let hit = game
        .level
        .clip(
            &*game.host,
            eye,
            to,
            ClipBlock::Outline,
            ClipFluid::SourceOnly,
        )
        .filter(|hit| !hit.miss)?;
    let out = match hit.face {
        BlockFace::Down => [0, -1, 0],
        BlockFace::Up => [0, 1, 0],
        BlockFace::North => [0, 0, -1],
        BlockFace::South => [0, 0, 1],
        BlockFace::West => [-1, 0, 0],
        BlockFace::East => [1, 0, 0],
        _ => return None,
    };
    Some((hit.block, at(hit.block, out)))
}

/// The cell a hit leads to: two below a bottom face, one beyond any other face.
fn beyond(hit: [i32; 3], from: [i32; 3]) -> Option<[i32; 3]> {
    let step = match std::array::from_fn::<i32, 3, _>(|i| from[i] - hit[i]) {
        [0, -1, 0] => [0, -2, 0],
        [0, 1, 0] => [0, 1, 0],
        [0, 0, -1] => [0, 0, -1],
        [0, 0, 1] => [0, 0, 1],
        [-1, 0, 0] => [-1, 0, 0],
        [1, 0, 0] => [1, 0, 0],
        _ => return None,
    };
    Some(at(hit, step))
}

/// The release: the player moves to the cell beyond the ray's hit when it and the one above are air.
fn teleport(game: &mut Game) {
    let Some((hit, from)) = look_hit(game, TELEPORT_REACH) else {
        return;
    };
    let Some(target) = beyond(hit, from) else {
        return;
    };
    if !(is_air(game, target) && is_air(game, at(target, [0, 1, 0]))) {
        return;
    }
    let Some(me) = player(game).map(|p| p.entity()) else {
        return;
    };
    me.reset_fall_distance(game.host);
    let to = [
        f64::from(target[0]) + 0.5,
        f64::from(target[1]),
        f64::from(target[2]) + 0.5,
    ];
    me.teleport_to(game.host, to, None);
}

/// The right click in the air: the first of water in the hit, water above it, lava in the hit, lava
/// above it goes to air. True when one did.
fn disintegrate(game: &mut Game) -> bool {
    let Some((hit, _)) = look_hit(game, DISINTEGRATE_REACH) else {
        return false;
    };
    let above = at(hit, [0, 1, 0]);
    for (cell, liquid) in [(hit, WATER), (above, WATER), (hit, LAVA), (above, LAVA)] {
        if game.native_block(cell) == liquid {
            game.set_block(cell, AIR);
            return true;
        }
    }
    false
}
