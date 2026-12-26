//! The world and personal anchors and the anchor sentinel (`TileAnchorWorld`, `TileAnchorPersonal`, `TileSentinel`).
//! An ender pearl gives `HOURS` of 72000 ticks, drained only while the anchor holds its chunks. Chunk tickets are
//! owned by the anchor's position, so they cannot clash with the carts' tickets.

use super::{machines, owner, screens};
use mod_api::*;
use rekkit_hooks::game::Stack;
use rekkit_hooks::{Entity, Game, machine};
use std::sync::Mutex;

const WORLD: &str = "world_anchor";
const PERSONAL: &str = "personal_anchor";
const SENTINEL: &str = "anchor_sentinel";
const PEARL: &str = "minecraft:ender_pearl";
const CROWBAR: &str = "railcraft:crowbar";
/// `anchors.refuel` and `personal.refuel`: the hours one pearl powers (`-1` would switch the fuel off).
const HOURS: i64 = 12;
const TICKS_PER_HOUR: i64 = 72_000;
/// `TileAnchorPersonal`: ticks the owner may be away before the anchor lets go.
const AWAY_LIMIT: u32 = 6_000;
/// `getMaxSentinelChunks`, the chunks from the anchor to its sentinel.
const SENTINEL_CHUNKS: usize = 9;
/// `SENTINEL_CHECK`: how often the anchor looks for its sentinel.
const SENTINEL_CHECK: i64 = 128;

/// Crowbar pairings: a player's last clicked sentinel (`TileAnchorWorld.pairingMap`).
static PAIRS: Mutex<Vec<(u128, DimensionKey, [i32; 3])>> = Mutex::new(Vec::new());
/// Changes made by a click, applied to the anchor's state on its next tick.
static ORDERS: Mutex<Vec<([i32; 3], Order)>> = Mutex::new(Vec::new());
/// Anchors holding chunks, so a broken one lets go within a tick.
static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    World,
    Personal,
}

#[derive(Clone, Copy)]
enum Order {
    Sentinel([i32; 3]),
}

struct Held {
    level: LevelRef,
    pos: [i32; 3],
    block: &'static str,
    chunks: Vec<[i32; 2]>,
}

/// The state kept in the anchor's block entity.
#[derive(Default, ::serde::Serialize, ::serde::Deserialize)]
struct State {
    /// Ticks of fuel left; drains only while the chunks are held.
    fuel: i64,
    /// Ticks the owner has been offline.
    away: u32,
    sentinel: Option<[i32; 3]>,
    /// The chunks the ticket holds now.
    held: Vec<[i32; 2]>,
}

/// The anchor's 3x3 chunks, and the chunks between it and its sentinel when both share a chunk column or row.
fn chunks_of(pos: [i32; 3], sentinel: Option<[i32; 3]>) -> Vec<[i32; 2]> {
    let (cx, cz) = (pos[0] >> 4, pos[2] >> 4);
    let mut all: Vec<[i32; 2]> = (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dz| [cx + dx, cz + dz]))
        .collect();
    if let Some(s) = sentinel {
        let (sx, sz) = (s[0] >> 4, s[2] >> 4);
        let most = SENTINEL_CHUNKS as i32 - 1;
        if sx == cx {
            let dir = (sz - cz).signum();
            let steps = (sz - cz).abs().min(most);
            all.extend((0..=steps).map(|i| [cx, cz + i * dir]));
        } else if sz == cz {
            let dir = (sx - cx).signum();
            let steps = (sx - cx).abs().min(most);
            all.extend((0..=steps).map(|i| [cx + i * dir, cz]));
        }
    }
    all.sort_unstable();
    all.dedup();
    all
}

fn hold(game: &mut Game, pos: [i32; 3], chunks: &[[i32; 2]], on: bool) {
    let Some(&tickets) = super::cart_kinds::TICKETS.get() else {
        return;
    };
    for &chunk in chunks {
        ChunkRef::new(game.level, chunk).set_mod_forced(
            game.host,
            tickets,
            TicketOwner::Block(pos),
            on,
            false,
        );
    }
}

fn remember(level: LevelRef, pos: [i32; 3], block: &'static str, chunks: &[[i32; 2]]) {
    if let Ok(mut held) = HELD.lock() {
        held.retain(|h| h.pos != pos);
        if !chunks.is_empty() {
            held.push(Held {
                level,
                pos,
                block,
                chunks: chunks.to_vec(),
            });
        }
    }
}

/// `TileAnchorWorld.tick` for one anchor: refuel from a pearl, hold or release the chunks, and drain the fuel.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let block = match kind {
        Kind::World => WORLD,
        Kind::Personal => PERSONAL,
    };
    let mut state = machine::load::<State>(&entity.nbt).unwrap_or_default();
    if let Ok(mut orders) = ORDERS.lock() {
        orders.retain(|(at, order)| {
            if *at != pos {
                return true;
            }
            match *order {
                Order::Sentinel(s) => state.sentinel = Some(s),
            }
            false
        });
    }
    let owner = owner::in_data(&entity.nbt);
    if let Some(owner) = owner {
        state.away = if game.host.player(owner).is_some() {
            0
        } else {
            state.away.saturating_add(1)
        };
    }
    if game.game_time() % SENTINEL_CHECK == 0
        && state
            .sentinel
            .is_some_and(|s| game.native_block(s) != format!("railcraft:{SENTINEL}"))
    {
        state.sentinel = None;
    }
    if state.fuel <= 0 && take_pearl(game, entity) {
        state.fuel = HOURS * TICKS_PER_HOUR;
    }
    let powered = game.native_neighbor_signal(pos) > 0;
    let allowed = match kind {
        Kind::World => true,
        Kind::Personal => owner.is_some() && state.away < AWAY_LIMIT,
    };
    let want = !powered && allowed && state.fuel > 0;
    if want {
        state.fuel -= 1;
    }
    let next = if want {
        chunks_of(pos, state.sentinel)
    } else {
        Vec::new()
    };
    if next != state.held {
        hold(game, pos, &state.held, false);
        hold(game, pos, &next, true);
        remember(game.level, pos, block, &next);
        // The lit picture follows the ticket (`TileAnchorWorld.getBlockTexture`), set only on a change.
        if next.is_empty() != state.held.is_empty() {
            let lit = if next.is_empty() { "false" } else { "true" };
            game.native_set_block_property(pos, "active", lit);
        }
        state.held = next;
    }
    machine::store(&mut entity.nbt, &state);
}

/// Each tick: an anchor whose block is gone lets go of its chunks (`BlockEntity.setRemoved`).
pub fn level_tick(host: &mut dyn ServerHost) {
    let all: Vec<Held> = match HELD.lock() {
        Ok(mut held) => held.drain(..).collect(),
        Err(_) => return,
    };
    for anchor in all {
        let mut game = Game::at(host, anchor.level);
        let gone = game.is_loaded(anchor.pos)
            && game.native_block(anchor.pos) != format!("railcraft:{}", anchor.block);
        if gone {
            hold(&mut game, anchor.pos, &anchor.chunks, false);
        } else {
            remember(anchor.level, anchor.pos, anchor.block, &anchor.chunks);
        }
    }
}

/// A server stop forgets every anchor's chunks.
pub fn stopped() {
    if let Ok(mut held) = HELD.lock() {
        held.clear();
    }
    if let Ok(mut pairs) = PAIRS.lock() {
        pairs.clear();
    }
    if let Ok(mut orders) = ORDERS.lock() {
        orders.clear();
    }
}

/// `TileAnchorWorld.useItem`'s pearl: one ender pearl from the working slot powers the anchor for `HOURS`.
fn take_pearl(game: &mut Game, entity: &mut Entity) -> bool {
    let Some(slot) = entity.items.first_mut() else {
        return false;
    };
    let Some(held) = slot.as_ref().map(|stack| game.stack(stack)) else {
        return false;
    };
    if held.item != PEARL {
        return false;
    }
    *slot = if held.count <= 1 {
        None
    } else {
        game.engine(&Stack {
            item: held.item,
            count: held.count - 1,
            damage: 0,
            extra: None,
        })
    };
    true
}

fn order(pos: [i32; 3], order: Order) {
    if let Ok(mut orders) = ORDERS.lock() {
        orders.push((pos, order));
    }
}

#[mod_api::horizon_part]
impl BlockPart for AnchorBlock {
    /// `TileAnchorWorld.owner`: the placer owns the anchor (the personal anchor's owner).
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main {
            return None;
        }
        let pos = click.pos;
        // A crowbar with a sentinel paired to this player sets it (`TileAnchorWorld.blockActivated`).
        let held = click.stack;
        let crowbar = match held {
            Some(stack) => Game::new(host)?.item_id(stack.item()) == CROWBAR,
            None => false,
        };
        if crowbar {
            let level = host.player(click.player)?.level(host)?;
            let (dimension, sentinel) = PAIRS
                .lock()
                .ok()?
                .iter()
                .find(|(uuid, _, _)| *uuid == click.player)
                .map(|(_, d, s)| (*d, *s))?;
            let name = match self.0 {
                Kind::World => WORLD,
                Kind::Personal => PERSONAL,
            };
            let names = [name, SENTINEL];
            let (ax, az) = (pos[0] >> 4, pos[2] >> 4);
            let (sx, sz) = (sentinel[0] >> 4, sentinel[2] >> 4);
            // `TileAnchorWorld.setSentinel`: other dimension is refused without a message.
            if dimension != level.dimension() {
                return Some(InteractionResult::Success);
            }
            if ax != sx && az != sz {
                say(
                    host,
                    click.player,
                    "gui.railcraft.anchor.pair.fail.alignment",
                    &names,
                );
            } else if (ax - sx).abs() > SENTINEL_CHUNKS as i32
                || (az - sz).abs() > SENTINEL_CHUNKS as i32
            {
                say(
                    host,
                    click.player,
                    "gui.railcraft.anchor.pair.fail.distance",
                    &names,
                );
            } else {
                order(pos, Order::Sentinel(sentinel));
            }
            return Some(InteractionResult::Success);
        }
        let level = host.player(click.player)?.level(host)?;
        open(host, level, click.player, pos)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.player(click.player)?.level(host)?;
        open(host, level, click.player, click.pos)
    }
}

/// A chat line from the anchor's messages, with the block names it takes.
fn say(host: &mut dyn ServerHost, player: u128, key: &str, names: &[&str]) {
    let Some(player) = host.player(player) else {
        return;
    };
    let args = names
        .iter()
        .map(|name| Text::translate(format!("block.railcraft.{name}"), Vec::new()))
        .collect();
    if let Err(error) = player.tell(host, Text::translate(key, args)) {
        log::error!("railcraft anchor: {error:?}");
    }
}

/// `TileMachineBase#blockActivated`: the screen opens unless the player sneaks.
fn open(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: u128,
    pos: [i32; 3],
) -> Option<InteractionResult> {
    let mut game = Game::at(host, level).with_player(player, None);
    if game.is_sneaking() {
        return None;
    }
    let player = game.host.player(player)?;
    game.open_menu(pos, player)
        .then_some(InteractionResult::Success)
}

#[mod_api::horizon_part]
impl BlockEntityPart for AnchorBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let kind = self.0;
        machines::ticked(host, event, move |game, pos, entity| {
            tick(game, pos, entity, kind)
        });
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        // The personal anchor shows the world anchor's sheet: one slot, the same layout.
        screens::sheet(WORLD).map(screens::screen)
    }
}

/// The anchor's block entity: one part for both anchors, told apart by kind.
pub struct AnchorBlock(pub Kind);

/// The sentinel: a crowbar click on it pairs the clicking player with it.
pub struct SentinelBlock;

#[mod_api::horizon_part]
impl BlockPart for SentinelBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main {
            return None;
        }
        let held = click.stack?;
        if Game::new(host)?.item_id(held.item()) != CROWBAR {
            return None;
        }
        let pos = click.pos;
        let level = host.player(click.player)?.level(host)?;
        let dimension = level.dimension();
        if let Ok(mut pairs) = PAIRS.lock() {
            pairs.retain(|(uuid, _, _)| *uuid != click.player);
            pairs.push((click.player, dimension, pos));
        }
        say(
            host,
            click.player,
            "gui.railcraft.anchor.pair.start",
            &[SENTINEL],
        );
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in [(WORLD, Kind::World), (PERSONAL, Kind::Personal)] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, AnchorBlock(kind)) {
            log::error!("railcraft:{name}: {error:?}");
        }
        if let Some(sheet) = screens::sheet(WORLD) {
            screens::container(r, name, sheet, [&[], &[], &[]]);
        }
    }
    let key = r.block_key(&super::id(SENTINEL));
    r.block_part(key, SentinelBlock);
}
