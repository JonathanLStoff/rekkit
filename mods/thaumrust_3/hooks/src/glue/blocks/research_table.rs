//! The research table: its slots and menu, the aspects it offers, its two buttons and what it saves. The rules are in
//! `tc::research_table`; how it is built and broken is `research_table_structure`'s.
//!
//! Two other modules hand their part over in their `register`:
//! - `research_table_bonus`: what the surroundings add to the offered aspects, with [`bonuses_with`].
//! - `research_table_screen`: what is drawn over the panel, and the tooltips, with [`look_with`]. It reads the
//!   offered aspects and the switch with `Shown::from_data(event.data)` and asks [`button_usable`]. The panel, the
//!   slots and the clicks are here.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::aspects::aspect::Aspect;
use tc::bellows::Facing;
use tc::items::research_items::NOTES;
use tc::research::notes::Press;
use tc::research_table::structure::{Half, RESEARCH_TABLE as BLOCK};
use tc::research_table::{
    Button, INVENTORY, ITEMS, InSlot, KNOWLEDGE_FRAGMENT, NOTES_SLOT, Offered, PAPER, PAPER_SLOT,
    PAUSE_MS, SCREEN, SLOTS, Shown, accepts, chances, in_reach, offered, places, press, strongest,
    usable,
};

use super::research_table_structure::{holder, throw_out};
use crate::glue::derived_aspects::{Bonus, on_server};
use crate::glue::items::research_items;
use crate::glue::{config, research};

const PICTURE: &str = "thaumrust_3:gui/guiresearchtable";
/// 1 while the switch is at "Cursory", as the original saves it. A new table has none and is at "Cursory" too.
const SAFE: &str = "Safe";

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Opened);
    let entity = r.block_entity_type("research_table");
    let entity = entity.blocks(&["research_table"]).build();
    if let Err(error) = r.block_entity_part(&entity, TableEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
    let all: Vec<usize> = (0..SLOTS).collect();
    // Without `block_container_keeps_contents`: the engine scatters what is in it.
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            faces: std::array::from_fn(|_| all.clone()),
            inputs: all.clone(),
            outputs: all,
            menu: Some(BLOCK.into()),
        },
    );
    r.menu_part(BLOCK, Slots);
}

/// The bonuses of these aspects around a table, in the same order. Asked when the contents change, after every press
/// of the research button, when the screen opens and when the table is loaded.
pub type Bonuses = fn(&mut dyn ServerHost, LevelRef, [i32; 3], &[Aspect]) -> Vec<f32>;

static BONUSES: OnceLock<Bonuses> = OnceLock::new();

pub fn bonuses_with(bonuses: Bonuses) {
    // A second registration brings the same function.
    let _ = BONUSES.set(bonuses);
}

/// What `research_table_screen` adds to the panel.
pub struct Look {
    pub draw: fn(&dyn ClientHost, &mut ScreenDrawV2Event<'_>),
    pub tooltip: fn(&dyn ClientHost, &mut ScreenTooltipEvent<'_>),
}

static LOOK: OnceLock<Look> = OnceLock::new();

pub fn look_with(look: Look) {
    // As above.
    let _ = LOOK.set(look);
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

type Items = Vec<Option<ItemStack>>;

/// What a table offers, and the contents it was worked out from. Not saved.
struct Worked {
    items: Items,
    offered: Offered,
    /// The last tick the table was there: after a gap it was loaded anew.
    tick: i64,
}

type Tables<K = (LevelRef, [i32; 3])> = HashMap<K, Worked>;

static WORKED: Mutex<Option<Tables>> = Mutex::new(None);

fn lives(worked: &Worked, now: i64) -> bool {
    (0..=1).contains(&(now - worked.tick))
}

/// What the table offers, if that was worked out from these contents and not forgotten since.
fn kept<K: Hash + Eq>(
    tables: &mut Option<Tables<K>>,
    table: &K,
    items: &Items,
    now: i64,
) -> Option<Offered> {
    let worked = tables.as_mut()?.get_mut(table)?;
    if !lives(worked, now) || worked.items != *items {
        return None;
    }
    worked.tick = now;
    Some(worked.offered)
}

/// The table works out its aspects and bonuses again, also if its contents stay the same.
fn forget<K: Hash + Eq>(tables: &mut Option<Tables<K>>, table: &K) {
    if let Some(tables) = tables {
        tables.remove(table);
    }
}

/// Works out what the table offers if its contents changed or it was forgotten, else gives what it did.
fn offers(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], items: &Items) -> Offered {
    let now = level.game_time(&*host).unwrap_or(0);
    let old = kept(&mut lock(&WORKED), &(level, pos), items, now);
    if let Some(offered) = old {
        return offered;
    }
    let stacks = items.iter().take(ITEMS.end).flatten();
    let best = strongest(stacks.map(|stack| on_server(&*host, stack, Bonus::With)));
    let aspects: Vec<Aspect> = best.iter().map(|&(aspect, _)| aspect).collect();
    let bonuses = match BONUSES.get() {
        Some(bonuses) if !aspects.is_empty() => bonuses(host, level, pos, &aspects),
        _ => Vec::new(),
    };
    let offered = offered(&best, &bonuses);
    let mut tables = lock(&WORKED);
    let tables = tables.get_or_insert_default();
    // Those that are gone or unloaded.
    tables.retain(|&(there, _), worked| there != level || lives(worked, now));
    let new = Worked {
        items: items.clone(),
        offered,
        tick: now,
    };
    tables.insert((level, pos), new);
    offered
}

/// Players with a table open, and where the half with its contents stands.
static VIEWERS: Mutex<Vec<(u128, [i32; 3])>> = Mutex::new(Vec::new());

/// `menu_closed`.
pub fn closed(event: &MenuClosedEvent) {
    lock(&VIEWERS).retain(|&(player, _)| player != event.uuid);
}

/// `server_stopped`: the next world starts with none.
pub fn stopped() {
    lock(&VIEWERS).clear();
    *lock(&WORKED) = None;
}

/// Closes the screen of everyone who went too far away.
fn check_reach(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let here: Vec<u128> = lock(&VIEWERS)
        .iter()
        .filter(|(_, at)| *at == pos)
        .map(|&(player, _)| player)
        .collect();
    for uuid in here {
        let entity = host.player(uuid).map(|player| player.entity());
        let there = entity.and_then(|entity| entity.level(&*host));
        // Changing the dimension closes a menu, so this one is open at the same place in another.
        if there.is_some_and(|there| there != level) {
            continue;
        }
        let at = entity.and_then(|entity| entity.position(&*host));
        if at.is_none_or(|at| !in_reach(pos, at)) {
            lock(&VIEWERS).retain(|&viewer| viewer != (uuid, pos));
            host.close_menu(uuid);
        }
    }
}

/// What `can_place_item` needs, which has no host to ask.
struct Keys {
    /// The states of the half with the contents.
    mains: Vec<BlockState>,
    notes: Option<ItemKey>,
    paper: Option<ItemKey>,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

fn item(host: &dyn Host, id: &str) -> Option<ItemKey> {
    host.item_key(&Identifier::parse(id).ok()?)
}

fn keys(host: &dyn Host) -> &'static Keys {
    KEYS.get_or_init(|| {
        let halves = Facing::ALL.map(|facing| Half { main: true, facing });
        let states = halves.iter().map(|half| host.block_state_id(&half.state()));
        Keys {
            mains: states.flatten().collect(),
            notes: item(host, NOTES),
            paper: item(host, PAPER),
        }
    })
}

fn is_thorough(nbt: &Compound) -> bool {
    matches!(nbt.get(&SAFE.into()), Some(Tag::Byte(0)))
}

fn is_item(host: &dyn Host, stack: Option<&ItemStack>, id: &str) -> bool {
    stack.is_some_and(|stack| stack.item().id(host) == id)
}

fn in_slot<'a>(host: &dyn Host, stack: Option<&'a ItemStack>) -> InSlot<&'a ItemStack> {
    match stack {
        None => InSlot::Empty,
        Some(notes) if is_item(host, stack, NOTES) => InSlot::Notes(notes),
        Some(_) => InSlot::Other,
    }
}

fn take_one(slot: &mut Option<ItemStack>) {
    *slot = slot.take().and_then(|stack| stack.shrink(1));
}

/// Does what a press of the research button does to the slots; false if it does nothing.
fn research(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    player: u128,
    items: &mut Items,
    thorough: bool,
) -> bool {
    let list = research::list(&*host);
    let known = research::known(host, player);
    let offered = offers(host, level, pos, items);
    let chances = chances(config::current(host.config_files()), thorough);
    let seed = level.with_random(host, |random| random.next_long());
    let mut rng = XorShift64::new(seed.unwrap_or(1) as u64);
    let slot = match in_slot(&*host, items[NOTES_SLOT].as_ref()) {
        InSlot::Empty => InSlot::Empty,
        InSlot::Notes(notes) => InSlot::Notes(research_items::read(&list, notes)),
        InSlot::Other => InSlot::Other,
    };
    let paper = is_item(&*host, items[PAPER_SLOT].as_ref(), PAPER);
    let Some(pressed) = press(&list, &known, slot, paper, &offered, chances, &mut rng) else {
        return false;
    };
    if let Some(notes) = &pressed.notes {
        let made = match notes {
            Press::Notes { note, .. } => {
                research_items::written(&*host, &list, note, items[NOTES_SLOT].as_ref())
            }
            Press::Fragments(count) => item(&*host, KNOWLEDGE_FRAGMENT)
                .and_then(|fragment| ItemStack::new(fragment, u32::from(*count))),
        };
        if made.is_none() {
            log::error!("{BLOCK}: the notes at {pos:?} were not made");
            return false;
        }
        items[NOTES_SLOT] = made;
    }
    if pressed.uses_paper {
        take_one(&mut items[PAPER_SLOT]);
    }
    for (slot, lost) in items[ITEMS].iter_mut().zip(pressed.losses) {
        if lost {
            take_one(slot);
        }
    }
    true
}

/// Opens the half with the contents, whichever was clicked.
struct Opened;

#[mod_api::horizon_part]
impl BlockPart for Opened {
    /// Always answers: else the engine would open the clicked half, for a sneaking player too.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = host.level(click.dimension.key().id())?;
        if player.is_secondary_use_active(&*host) == Some(true) {
            return Some(InteractionResult::Fail);
        }
        let holder = holder(&*host, level, click.pos);
        let entity = holder.and_then(|pos| Some((pos, host.block_entity(level, pos)?)));
        let Some((pos, entity)) = entity else {
            return Some(InteractionResult::Fail);
        };
        // The bonuses are looked up again for each opening.
        forget(&mut lock(&WORKED), &(level, pos));
        match player.open_menu(host, entity) {
            Ok(true) => {
                // `closed` has heard of the menu this one replaced by now.
                let mut viewers = lock(&VIEWERS);
                viewers.retain(|&(viewer, _)| viewer != click.player);
                viewers.push((click.player, pos));
            }
            Ok(false) => {}
            Err(error) => log::error!("{BLOCK} at {pos:?} did not open: {error:?}"),
        }
        Some(InteractionResult::SuccessServer)
    }
}

struct TableEntity;

#[mod_api::horizon_part]
impl BlockPart for TableEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for TableEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// Keeps what the screen is told up to date.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let state = level.block_state(&*host, pos);
        if !state.is_some_and(|state| keys(&*host).mains.contains(&state)) {
            return;
        }
        check_reach(host, level, pos);
        event.entity.items.resize(SLOTS, None);
        let shown = Shown {
            thorough: is_thorough(&event.entity.nbt),
            offered: offers(host, level, pos, &event.entity.items),
        };
        let data = shown.to_data();
        if event.entity.data != data {
            event.entity.data = data;
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    /// Every side fills it, but only the half with the contents, and each slot takes what it takes by hand.
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        // Unknown before the first tick of any table.
        let Some(keys) = KEYS.get() else {
            return Some(false);
        };
        let slot = event.slot as usize;
        let item = Some(event.stack.item());
        let takes = match slot {
            NOTES_SLOT => item == keys.notes,
            PAPER_SLOT => item == keys.paper,
            _ => ITEMS.contains(&slot),
        };
        Some(takes && keys.mains.contains(&event.state))
    }

    fn pre_remove_side_effects(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        throw_out(&*level, event);
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let (player, pos) = (event.context.player, event.context.pos);
        let Some(button) = Button::from_id(event.context.id) else {
            return;
        };
        let entity = host.player(player).map(|player| player.entity());
        let Some(level) = entity.and_then(|entity| entity.level(&*host)) else {
            return;
        };
        let thorough = is_thorough(&event.entity.nbt);
        match button {
            Button::Research => {
                event.entity.items.resize(SLOTS, None);
                let items = &mut event.entity.items;
                let done = research(host, level, pos, player, items, thorough);
                // `TileResearchTable#startResearch`: whatever came of the press, and only after it.
                forget(&mut lock(&WORKED), &(level, pos));
                if !done {
                    return;
                }
            }
            Button::Switch => {
                let safe = Tag::Byte(i8::from(thorough));
                event.entity.nbt.insert(SAFE.into(), safe);
            }
        }
        let (sound, volume, pitch) = button.sound();
        let at = pos.map(f64::from);
        level.play_sound(host, sound, at, SoundSource::Blocks, volume, pitch);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SCREEN[0],
            height: SCREEN[1],
            slots: places().into_iter().map(Some).collect(),
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let [x, y] = event.origin;
        let [width, height] = SCREEN;
        let part = [0.0, 0.0, width, height];
        event
            .draw
            .sprite(PICTURE, part, [x, y, width, height], None);
        if let Some(look) = LOOK.get() {
            (look.draw)(host, event);
        }
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if let Some(look) = LOOK.get() {
            (look.tooltip)(host, event);
        }
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let mut paused = lock(&PAUSED);
        if paused.is_some_and(|until| Instant::now() < until) {
            return None;
        }
        let button = Button::at(event.at, button_usable(host, event.data))?;
        if button == Button::Research {
            *paused = Some(Instant::now() + Duration::from_millis(PAUSE_MS));
        }
        Some(button as i32)
    }
}

/// Until when this client's buttons are dead after a press.
static PAUSED: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether a press was so short ago that the buttons are still dead.
pub fn paused() -> bool {
    lock(&PAUSED).is_some_and(|until| Instant::now() < until)
}

/// Whether the research button of the open screen does anything, [`paused`] aside; `data` is the screen event's.
pub fn button_usable(host: &dyn ClientHost, data: &[i32]) -> bool {
    let Some(menu) = host.screen_menu() else {
        return false;
    };
    let slot = |slot| menu.slot(host, slot).flatten();
    let (notes, paper) = (slot(NOTES_SLOT), slot(PAPER_SLOT));
    let notes = in_slot(host, notes.as_ref());
    let paper = is_item(host, paper.as_ref(), PAPER);
    usable(&Shown::from_data(data).offered, &notes, paper)
}

struct Slots;

#[mod_api::horizon_part]
impl MenuPart for Slots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= accepts(event.slot, &event.stack.item().id(host));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: [i32; 3] = [1, 64, 1];

    fn worked_at(tick: i64, items: &Items) -> Option<Tables<[i32; 3]>> {
        let worked = Worked {
            items: items.clone(),
            offered: Offered::default(),
            tick,
        };
        Some(HashMap::from([(TABLE, worked)]))
    }

    #[test]
    fn the_bonuses_are_kept_while_nothing_happens() {
        let items = vec![None; SLOTS];
        let mut tables = worked_at(10, &items);
        for now in 10..15 {
            assert!(kept(&mut tables, &TABLE, &items, now).is_some());
        }
        // Loaded anew.
        assert!(kept(&mut tables, &TABLE, &items, 20).is_none());
    }

    #[test]
    fn a_press_that_changed_no_stack_has_the_bonuses_worked_out_again() {
        let items = vec![None; SLOTS];
        let mut tables = worked_at(10, &items);
        assert!(kept(&mut tables, &TABLE, &items, 10).is_some());
        forget(&mut tables, &TABLE);
        assert!(kept(&mut tables, &TABLE, &items, 10).is_none());
    }
}
