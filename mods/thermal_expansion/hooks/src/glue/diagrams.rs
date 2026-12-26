//! Diagrams. A schematic is a 3x3 recipe kept in its own stack (custom data `schematic`, as JSON): its
//! window is a phantom grid where a click copies one of the cursor's item and never uses it up, and
//! the output is what the engine crafts from the grid. A redprint copies a machine's sides and redstone
//! control when it is empty, and pastes them onto a machine of the same kind when it holds them. Sneaking
//! clears a schematic's or a redprint's data, on a block or in the air.

use super::machines::KINDS;
use super::sides;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use thermal::machine::{Kind, Redstone};

const NS: &str = "thermal_expansion";
/// The custom data key a schematic keeps its recipe under.
const KEY: &str = "schematic";
/// The custom data key a redprint keeps a machine's settings under.
const PRINT: &str = "redprint";
const SCHEMATIC: &str = "thermal_expansion:diagram_schematic";
const REDPRINT: &str = "thermal_expansion:diagram_redprint";
const MENU: &str = "thermal_expansion:diagram_schematic";
const TITLE: &str = "Schematic";
const PICKUP: i32 = 0;
const GRID: usize = 9;

/// The windows open on a schematic: (player, window, the hand it was opened from). In memory only.
static OPEN: Mutex<Vec<(u128, i32, Hand)>> = Mutex::new(Vec::new());

fn open_windows() -> MutexGuard<'static, Vec<(u128, i32, Hand)>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One cell of a schematic: the item, and the ore tag and fluid the assembler may use instead.
#[derive(Serialize, Deserialize)]
struct Cell {
    item: String,
    ore: Option<String>,
    fluid: Option<String>,
    mb: u32,
}

#[derive(Serialize, Deserialize)]
struct Output {
    item: String,
    count: u32,
}

#[derive(Serialize, Deserialize)]
struct Recipe {
    cells: Vec<Option<Cell>>,
    output: Option<Output>,
}

/// A redprint's saved settings: the machine's block, its sides and its redstone control.
#[derive(Serialize, Deserialize)]
struct Print {
    block: String,
    sides: [usize; 6],
    redstone: Redstone,
}

/// The grid a schematic holds, `GRID` long. None when its recipe cannot be read: then nothing is written.
fn load(game: &Game, held: &ItemStack) -> Option<Vec<Option<Stack>>> {
    let Some(text) = bridge::custom_data_text(game.stack(held).extra.as_deref()).remove(KEY) else {
        return Some(vec![None; GRID]);
    };
    let recipe: Recipe = ::serde_json::from_str(&text).ok()?;
    if recipe.cells.len() != GRID {
        return None;
    }
    Some(
        recipe
            .cells
            .into_iter()
            .map(|cell| {
                cell.map(|cell| Stack {
                    item: cell.item,
                    count: 1,
                    damage: 0,
                    extra: None,
                })
            })
            .collect(),
    )
}

/// The schematic `held` with `grid` as its recipe and the engine's craft of it as its output.
fn pack(game: &Game, held: &ItemStack, grid: &[Option<Stack>]) -> Option<ItemStack> {
    let cells = grid
        .iter()
        .map(|slot| {
            slot.as_ref().map(|stack| Cell {
                item: stack.item.clone(),
                ore: None,
                fluid: None,
                mb: 0,
            })
        })
        .collect();
    let output = game.craft(grid).map(|(made, _)| Output {
        item: made.item,
        count: made.count,
    });
    let json = ::serde_json::to_string(&Recipe { cells, output }).ok()?;
    let mut stack = game.engine(&game.stack(held))?;
    bridge::set_custom_data(&mut stack, &HashMap::from([(KEY.into(), json)]), None);
    Some(stack)
}

/// The grid as the client shows it.
fn pictures(game: &Game, grid: &[Option<Stack>]) -> Vec<Option<ItemStack>> {
    grid.iter()
        .map(|slot| slot.as_ref().and_then(|stack| game.engine(stack)))
        .collect()
}

fn is_schematic(game: &Game, held: &ItemStack) -> bool {
    game.item_id(held.item()) == SCHEMATIC
}

/// Writes `new` into `place` if it still holds `old`; Err, and nothing changed, otherwise.
fn swap(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    place: &ItemPlace,
    old: &ItemStack,
    new: &ItemStack,
) -> Result<(), ()> {
    if place.stack(host).as_ref() != Some(old) {
        return Err(());
    }
    if place.extract(host, tx, &ItemResource::of(old), old.count()) != old.count() {
        return Err(());
    }
    if place.insert(host, tx, &ItemResource::of(new), new.count()) != new.count() {
        return Err(());
    }
    Ok(())
}

/// Replaces the held stack `old` with `new` in one transaction.
fn save(game: &mut Game, place: &ItemPlace, old: &ItemStack, new: &ItemStack) -> bool {
    game.host
        .transaction(|host, tx| swap(host, tx, place, old, new))
        .is_ok()
}

/// The schematic in `hand` is open: the window of `uuid` is its grid.
fn hand_open(uuid: u128, window: i32) -> Option<Hand> {
    open_windows()
        .iter()
        .find(|entry| entry.0 == uuid && entry.1 == window)
        .map(|entry| entry.2)
}

/// Opens the schematic in `hand` for `uuid` and shows its grid. Nothing opens if the recipe cannot be read.
fn open(host: &mut dyn ServerHost, uuid: u128, hand: Hand) {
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
    let Some(game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let Some(held) = place.stack(&mut *game.host) else {
        return;
    };
    if !is_schematic(&game, &held) {
        return;
    }
    let Some(grid) = load(&game, &held) else {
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
        // One schematic window a player: a reopen replaces the old one's entry.
        let mut open = open_windows();
        open.retain(|entry| entry.0 != uuid);
        open.push((uuid, window, hand));
    }
    let _ = game
        .host
        .menu_set_items(uuid, window, pictures(&game, &grid));
}

/// A click in a schematic's window: only PICKUP with button 0 or 1 on the grid. A click copies the
/// cursor's item into the cell as one, or clears the cell when the cursor is empty. The cursor never moves.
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
    if slot >= GRID || mode != PICKUP || !matches!(button, 0 | 1) {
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
    if !is_schematic(&game, &held) {
        return;
    }
    let Some(mut grid) = load(&game, &held) else {
        return;
    };
    let cursor = menu.cursor();
    let cursor_raw = cursor.stack(&mut *game.host);
    if cursor_raw.as_ref() == Some(&held) {
        return;
    }
    grid[slot] = cursor_raw.as_ref().map(|stack| Stack {
        count: 1,
        ..game.stack(stack)
    });
    let Some(new_held) = pack(&game, &held, &grid) else {
        return;
    };
    if !save(&mut game, &place, &held, &new_held) {
        return;
    }
    let _ = game
        .host
        .menu_set_items(uuid, window, pictures(&game, &grid));
}

/// The window closed: it is no longer a schematic's. The recipe stays in the schematic.
pub fn closed(uuid: u128, window: i32) {
    open_windows().retain(|entry| (entry.0, entry.1) != (uuid, window));
}

/// The machine kind of the block at `pos`, if it is one of ours.
fn kind_at(game: &Game, pos: [i32; 3]) -> Option<(String, Kind)> {
    let block = game.native_block(pos);
    let (_, kind) = *KINDS
        .iter()
        .find(|(name, _)| block == format!("{NS}:{name}"))?;
    Some((block, kind))
}

/// Writes the machine's sides and redstone control into the redprint `held` in `place`.
fn copy(
    game: &mut Game,
    place: &ItemPlace,
    pos: [i32; 3],
    kind: Kind,
    block: String,
    held: &ItemStack,
) -> bool {
    let Some(state) =
        game.native_with_mod_block_entity(pos, |other| sides::from_nbt(kind, &other.nbt))
    else {
        return false;
    };
    let print = Print {
        block,
        sides: state.sides,
        redstone: state.redstone,
    };
    let Ok(json) = ::serde_json::to_string(&print) else {
        return false;
    };
    let Some(mut new) = game.engine(&game.stack(held)) else {
        return false;
    };
    bridge::set_custom_data(&mut new, &HashMap::from([(PRINT.into(), json)]), None);
    save(game, place, held, &new)
}

/// Applies the redprint's settings to the machine at `pos` when it holds the same block.
fn paste(game: &mut Game, pos: [i32; 3], kind: Kind, block: &str, held: &ItemStack) -> bool {
    let Some(text) = bridge::custom_data_text(game.stack(held).extra.as_deref()).remove(PRINT)
    else {
        return false;
    };
    let Ok(print) = ::serde_json::from_str::<Print>(&text) else {
        return false;
    };
    if print.block != block {
        return false;
    }
    game.native_with_mod_block_entity(pos, |other| {
        let mut state = sides::from_nbt(kind, &other.nbt);
        if state.flags.reconfig_sides {
            state.sides = print.sides;
        }
        if state.flags.redstone_control {
            state.redstone = print.redstone;
        }
        machine::store(&mut other.nbt, &state);
    })
    .is_some()
}

/// `ItemDiagram`: sneaking clears the data a diagram in `hand` holds (a schematic's recipe or a redprint's
/// settings), on a block or in the air. Returns whether anything was cleared.
fn sneak_clear(host: &mut dyn ServerHost, player: u128, hand: Hand) -> bool {
    let Some(mut game) = Game::new(host).map(|game| game.with_player(player, None)) else {
        return false;
    };
    if !game.is_sneaking() {
        return false;
    }
    let place = ItemPlace::PlayerHand { player, hand };
    let Some(held) = place.stack(&mut *game.host) else {
        return false;
    };
    let data = bridge::custom_data(&held);
    if !data.contains_key(KEY) && !data.contains_key(PRINT) {
        return false;
    }
    let Some(mut new) = game.engine(&game.stack(&held)) else {
        return false;
    };
    bridge::remove_custom_data(&mut new, KEY);
    bridge::remove_custom_data(&mut new, PRINT);
    save(&mut game, &place, &held, &new)
}

struct SchematicMenu;

#[mod_api::horizon_part]
impl MenuPart for SchematicMenu {
    /// Every click is the mod's own (`clicked`); this only keeps the client from predicting one.
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = false;
        }
    }
}

/// The schematic: right click opens its grid.
struct SchematicItem;

#[mod_api::horizon_part]
impl ItemPart for SchematicItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if sneak_clear(host, event.player, event.hand) {
            return Some(InteractionResult::Success);
        }
        open(host, event.player, event.hand);
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        sneak_clear(host, event.player, event.hand);
        None
    }
}

/// The redprint (`ItemDiagram.onItemUseFirst`): on one of our machines, an empty redprint copies the machine's
/// settings and a redprint holding data pastes them onto the machine. Sneaking clears the redprint first. A click
/// on any block is used up by a redprint, as the original does.
struct RedprintItem;

#[mod_api::horizon_part]
impl ItemPart for RedprintItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        sneak_clear(host, event.player, event.hand).then_some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        sneak_clear(host, event.player, event.hand);
        let mut game = Game::new(host)?;
        let place = ItemPlace::PlayerHand {
            player: event.player,
            hand: event.hand,
        };
        if let (Some(held), Some((block, kind))) =
            (place.stack(&mut *game.host), kind_at(&game, event.pos))
        {
            if bridge::custom_data(&held).contains_key(PRINT) {
                paste(&mut game, event.pos, kind, &block, &held);
            } else {
                copy(&mut game, &place, event.pos, kind, block, &held);
            }
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, SchematicMenu);
    let schematic = r.item_key(SCHEMATIC);
    r.item_part(schematic, SchematicItem);
    let redprint = r.item_key(REDPRINT);
    r.item_part(redprint, RedprintItem);
}

/// The server stopped: no schematic window is open.
pub fn stopped() {
    open_windows().clear();
}
