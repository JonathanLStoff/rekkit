//! Diagrams. A schematic is a 3x3 recipe kept in its own stack (custom data `schematic`, as JSON): its
//! window is a phantom grid where a click copies one of the cursor's item and never uses it up, and
//! the output is what the engine crafts from the grid. A redprint copies a machine's sides and redstone
//! control when it is empty, and pastes them onto a machine of the same kind when it holds them. Sneaking
//! clears a schematic's or a redprint's data, on a block or in the air.

use super::machines::KINDS;
use super::sides;
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Game, Stack, bridge, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use thermal::machine::{Kind, Redstone};

const NS: &str = "thermal_rustpansion";
/// The custom data key a schematic keeps its recipe under.
const KEY: &str = "schematic";
/// The custom data key a redprint keeps a machine's settings under.
const PRINT: &str = "redprint";
const SCHEMATIC: &str = "thermal_rustpansion:diagram_schematic";
const REDPRINT: &str = "thermal_rustpansion:diagram_redprint";
const MENU: &str = "thermal_rustpansion:diagram_schematic";
const TITLE: &str = "Schematic";
const PICKUP: i32 = 0;
const GRID: usize = 9;
const SIZE: [f32; 2] = [176.0, 166.0];
/// The Accept button (x, y, width, height).
const ACCEPT: [f32; 4] = [110.0, 35.0, 50.0, 18.0];

/// A window open on a schematic: its grid is kept here until Accept writes it.
struct Window {
    player: u128,
    window: i32,
    hand: Hand,
    grid: Vec<Option<Stack>>,
}

/// The windows open on a schematic. In memory only.
static OPEN: Mutex<Vec<Window>> = Mutex::new(Vec::new());

fn open_windows() -> MutexGuard<'static, Vec<Window>> {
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
    // Not an extract and insert: those leave a creative player's hand as it was.
    place
        .edit(host, tx, |stack| *stack = new.clone())
        .then_some(())
        .ok_or(())
}

/// Replaces the held stack `old` with `new` in one transaction.
fn save(game: &mut Game, place: &ItemPlace, old: &ItemStack, new: &ItemStack) -> bool {
    game.host
        .transaction(|host, tx| swap(host, tx, place, old, new))
        .is_ok()
}

/// The schematic in a hand is open: the window of `uuid` is its grid.
fn hand_open(uuid: u128, window: i32) -> Option<(Hand, Vec<Option<Stack>>)> {
    open_windows()
        .iter()
        .find(|entry| entry.player == uuid && entry.window == window)
        .map(|entry| (entry.hand, entry.grid.clone()))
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
        open.retain(|entry| entry.player != uuid);
        open.push(Window {
            player: uuid,
            window,
            hand,
            grid: grid.clone(),
        });
    }
    let _ = game
        .host
        .menu_set_items(uuid, window, pictures(&game, &grid));
}

/// A click in a schematic's window: only PICKUP with button 0 or 1. On the grid it copies the cursor's
/// item into the cell as one, or clears the cell when the cursor is empty; the schematic is written only
/// by Accept. On the player's own slots it moves items as vanilla does, but never the open schematic.
pub fn clicked(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    slot: i32,
    button: i32,
    mode: i32,
) {
    let Some((hand, mut grid)) = hand_open(uuid, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(slot) else {
        return;
    };
    if mode != PICKUP || !matches!(button, 0 | 1) {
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
    let cursor = menu.cursor();
    let cursor_raw = cursor.stack(&mut *game.host);
    if cursor_raw.as_ref() == Some(&held) {
        return;
    }
    if let Some(index) = slot.checked_sub(GRID) {
        let right = button == 1;
        if let Some(edits) =
            super::carried::slot_edits(&mut game, uuid, cursor, index, right, &held, |_| true)
        {
            super::carried::commit(&mut game, &edits);
        }
        return;
    }
    grid[slot] = cursor_raw.as_ref().map(|stack| Stack {
        count: 1,
        ..game.stack(stack)
    });
    show(&mut game, uuid, window, grid);
}

/// Keeps `grid` as the window's and shows it.
fn show(game: &mut Game, uuid: u128, window: i32, grid: Vec<Option<Stack>>) {
    let shown = pictures(game, &grid);
    if let Some(entry) = open_windows()
        .iter_mut()
        .find(|entry| entry.player == uuid && entry.window == window)
    {
        entry.grid = grid;
    }
    let _ = game.host.menu_set_items(uuid, window, shown);
}

/// The Accept button (`ContainerAssembler.writeSchematic`): writes the grid into the held schematic and
/// empties the grid. A grid that crafts nothing is not written.
fn accept(host: &mut dyn ServerHost, uuid: u128) {
    let Some((window, hand, grid)) = open_windows()
        .iter()
        .find(|entry| entry.player == uuid)
        .map(|entry| (entry.window, entry.hand, entry.grid.clone()))
    else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let Some(held) = place.stack(&mut *game.host) else {
        return;
    };
    // A recipe that cannot be read is left alone.
    if !is_schematic(&game, &held) || load(&game, &held).is_none() || game.craft(&grid).is_none() {
        return;
    }
    let Some(new_held) = pack(&game, &held, &grid) else {
        return;
    };
    if save(&mut game, &place, &held, &new_held) {
        show(&mut game, uuid, window, vec![None; GRID]);
    }
}

/// The window closed: it is no longer a schematic's. The recipe stays in the schematic.
pub fn closed(uuid: u128, window: i32) {
    open_windows().retain(|entry| (entry.player, entry.window) != (uuid, window));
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

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let slots = (0..GRID)
            .map(|i| Some([30.0 + 18.0 * (i % 3) as f32, 17.0 + 18.0 * (i / 3) as f32]))
            .collect();
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots,
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let mut page = Page::new(
            event.draw,
            event.origin,
            "thermal_rustpansion:gui/schematic",
            SIZE,
        );
        page.title(TITLE, SIZE[0], 6.0);
        page.button(ACCEPT, "Accept");
    }

    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        super::screens::inside(ACCEPT, event.at).then_some(0)
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        accept(host, event.context.player);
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

/// A redprint in the main hand clicks the block at `pos`: an empty one takes the machine's settings, a
/// full one gives its own. Sneaking empties it first.
pub(super) fn redprint_click(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    sneak_clear(host, player, Hand::Main);
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let place = ItemPlace::PlayerHand {
        player,
        hand: Hand::Main,
    };
    if let (Some(held), Some((block, kind))) = (place.stack(&mut *game.host), kind_at(&game, pos)) {
        if bridge::custom_data(&held).contains_key(PRINT) {
            paste(&mut game, pos, kind, &block, &held);
        } else {
            copy(&mut game, &place, pos, kind, block, &held);
        }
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
        // The click on a block that has just copied a machine is followed by this one: it must not clear the copy.
        if Game::new(host)?.with_player(event.player, None).answered() {
            return None;
        }
        sneak_clear(host, event.player, event.hand).then_some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        redprint_click(host, event.player, event.pos);
        Game::new(host)?.with_player(event.player, None).answer()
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
