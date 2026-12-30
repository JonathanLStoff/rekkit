//! The arcane worktable: its slots and menu, the result for who looks into it, paying and crafting, the wand
//! that charges on it, and the wand that makes one of a table.
//!
//! The result is worked out each tick while someone looks. `menu_slot_pickup` lets it go only while the slots are
//! still those it was made from, so a click between two ticks cannot take a result that is out of date;
//! `menu_slot_take` then uses up the grid and pays.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_hooks::game::Stack;
use rekkit_hooks::{Game, bridge};
use tc::arcane_worktable::{
    BLOCK, GRID, INVENTORY, OUTPUT, Offer, SCREEN, SLOTS, TABLE, WAND, WAND_SOUND, accepts, choose,
    places,
};
use tc::aspects::table::Facts;
use tc::items::wand_vis::CastingWand;
use tc::recipes::book::grid_item;
use tc::recipes::grid::CraftGrid;

use super::wand_table::{Made, Tables, charge_wand, consume, put, shift_click, slots};
use crate::glue::aspect_table::GameFacts;
use crate::glue::items::casting_wand;
use crate::glue::{recipe_types, research};

const PICTURE: &str = "thaumrust_3:gui/gui_arcaneworkbench";

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Worktable);
    let entity = r.block_entity_type("arcane_worktable");
    let entity = entity.blocks(&["arcane_worktable"]).build();
    if let Err(error) = r.block_entity_part(&entity, WorktableEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
    r.block_container(&block, slots(BLOCK));
    // `pre_remove_side_effects` drops what is in it, without the result.
    r.block_container_keeps_contents(&block);
    r.menu_part(BLOCK, Worktable);
    for wand in CastingWand::ALL {
        let item = r.item_key(wand.id());
        r.item_part(item, OnTable);
    }
}

static OPEN: Tables<()> = Tables::new();

/// `mod_container_viewers`.
pub fn viewers(host: &dyn Host, event: &ModContainerViewersEvent<'_>) {
    OPEN.viewers(host, event);
}

/// `menu_closed`.
pub fn closed(event: &MenuClosedEvent) {
    OPEN.closed(event);
}

/// `server_stopped`.
pub fn stopped() {
    OPEN.stopped();
    asked().clear();
}

/// The result of the slots for this player (`ContainerArcaneWorkbench#a`).
fn offer(game: &mut Game, items: &[Option<ItemStack>], player: u128) -> Option<Offer<Made>> {
    let grid = items.get(GRID)?;
    let cells: Vec<Option<Stack>> = grid
        .iter()
        .map(|cell| Some(game.stack(cell.as_ref()?)))
        .collect();
    if cells.iter().all(Option::is_none) {
        return None;
    }
    let vanilla = game.craft(&cells).and_then(|(output, kept)| {
        let output = game.engine(&output)?;
        Some(Made { output, kept })
    });

    let who = game.host.player(player)?;
    let known = research::known(game.host, player);
    let host = &*game.host;
    let wand = items[WAND]
        .as_ref()
        .filter(|wand| CastingWand::from_id(&wand.item().id(host)).is_some());
    let creative = who.is_creative(host) == Some(true);
    choose(vanilla, wand.map(casting_wand::vis), creative, || {
        let list = research::list(host);
        let mut craft = CraftGrid::default();
        for (cell, stack) in craft.cells.iter_mut().zip(&cells) {
            *cell = stack.as_ref().map(|stack| grid_item(&bridge::stack(stack)));
        }
        let facts = GameFacts(host);
        let book = recipe_types::server_book(host);
        let recipe = book.find_arcane(
            &craft,
            |key| known.is_complete(&list, key),
            |item, tag| facts.in_tag(item, tag),
        )?;
        let output = game.engine(&bridge::engine_stack(&recipe.output))?;
        let kept = grid.iter().map(|cell| {
            let kept = host.item_crafting_remainder(cell.as_ref()?)?;
            Some(game.stack(&kept))
        });
        let kept = kept.collect();
        let cost = casting_wand::cost(host, who, i32::try_from(recipe.vis).unwrap_or(i32::MAX));
        Some((Made { output, kept }, cost))
    })
}

/// Puts the right result into the output, none if nobody looks.
fn refresh(game: &mut Game, pos: [i32; 3], items: &mut [Option<ItemStack>]) {
    OPEN.refresh(game, pos, items, |game, items, player| {
        offer(game, items, player).map(|offer| offer.made.output)
    });
}

/// Crafts as long as the same item comes out and fits: at most once for each item a cell can hold.
fn craft_all(game: &mut Game, player: PlayerRef, order: &[u32], items: &mut [Option<ItemStack>]) {
    const MOST: usize = 64;
    let mut first = None;
    for _ in 0..MOST {
        let Some(offer) = offer(game, items, player.uuid()) else {
            return;
        };
        let item = offer.made.output.item();
        if *first.get_or_insert(item) != item
            || put(game, player, order, &offer.made.output, true) > 0
        {
            return;
        }
        consume(game, items, offer.wand_left, offer.made.kept);
    }
}

/// `menu_slot_take`: a player took the result. The block's slots are written back already.
pub fn taken(host: &mut dyn ServerHost, event: &MenuSlotTakeEvent<'_>) {
    if event.menu != BLOCK || usize::try_from(event.slot) != Ok(OUTPUT) {
        return;
    }
    let Some(pos) = event.pos else {
        return;
    };
    let player = host.player(event.player);
    let Some(level) = player.and_then(|player| player.entity().level(&*host)) else {
        return;
    };
    let mut game = Game::at(host, level).with_player(event.player, None);
    let before = game.item_slots(pos);
    if before.len() != SLOTS {
        return;
    }
    let mut items = before.clone();
    match offer(&mut game, &items, event.player) {
        Some(offer) if offer.made.output.item() == event.taken.item() => {
            consume(&mut game, &mut items, offer.wand_left, offer.made.kept);
            // The original gives the whole result, whatever the click asked for.
            if let Some(rest) = event.left {
                let rest = game.stack(rest);
                game.give(&rest);
            }
        }
        _ => log::error!("{BLOCK}: a result was taken that its slots do not make"),
    }
    refresh(&mut game, pos, &mut items);
    for (slot, (new, old)) in (0u32..).zip(items.into_iter().zip(before)) {
        if new != old && !game.set_item_slot(pos, slot, new) {
            log::error!("{BLOCK}: slot {slot} was not changed");
        }
    }
    game.sync(pos);
}

struct Worktable;

#[mod_api::horizon_part]
impl BlockPart for Worktable {
    /// Only remembers who opens it; the engine opens the menu.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if let Some(level) = host.level(click.dimension.key().id()) {
            OPEN.edit(level, click.pos, |open| open.viewers.opened(click.player));
        }
        None
    }
}

struct WorktableEntity;

#[mod_api::horizon_part]
impl BlockPart for WorktableEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for WorktableEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let (level, pos) = (game.level, event.pos);

        let seen = OPEN.take_seen(&game, pos);
        let clicks = OPEN.edit(level, pos, |open| {
            for player in seen {
                open.viewers.seen(player);
            }
            std::mem::take(&mut open.clicks)
        });

        let mut items = event.entity.items.clone();
        items.resize(SLOTS, None);
        if let Some(wand) = &mut items[WAND] {
            charge_wand(&mut game, pos, wand);
        }
        for click in clicks {
            shift_click(&mut game, &mut items, click, craft_all);
        }
        refresh(&mut game, pos, &mut items);

        if items != event.entity.items {
            event.entity.items = items;
            *event.reply = BlockEntityTickReply::Changed;
            game.sync(pos);
        }
    }

    fn menu_quick_move(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveEvent<'_>,
    ) -> Flow {
        OPEN.note_click(&*host, event);
        Flow::Cancel
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let kept = event.entity.items.iter().skip(WAND);
        event.drops.extend(kept.flatten().cloned());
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

    /// The panel. The texts and the dim result are `arcane_worktable_screen`'s.
    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let [x, y] = event.origin;
        let [width, height] = SCREEN;
        let part = [0.0, 0.0, width, height];
        event
            .draw
            .sprite(PICTURE, part, [x, y, width, height], None);
        super::arcane_worktable_screen::draw(host, event);
    }
}

#[mod_api::horizon_part]
impl MenuPart for Worktable {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= accepts(event.slot, &event.stack.item().id(host));
        }
    }

    fn menu_slot_pickup(&self, _: &dyn Host, event: &mut MenuSlotPickupEvent<'_>) {
        OPEN.check_pickup(event);
    }

    fn menu_still_valid(&self, _: &dyn LoopContext, event: &mut MenuStillValidEvent<'_>) {
        OPEN.still_valid(event);
    }
}

/// A casting wand used on a table makes the worktable, with the wand on it (`ItemWandCasting#onItemUseFirst`).
struct OnTable;

/// Ticks between the click and its screen. A client picks the screen by the block it sees, and it sees the new block
/// only once the server has acknowledged the click, a tick later. Asked for sooner, it still finds the table there,
/// closes the menu again and loses the inventory that came with it: the wand would seem to stay in the hand.
const SCREEN_DELAY: u32 = 2;

/// A worktable made by a click, whose screen is still to open.
struct Asked<L> {
    level: L,
    pos: [i32; 3],
    player: u128,
    wait: u32,
}

static ASKED: Mutex<Vec<Asked<LevelRef>>> = Mutex::new(Vec::new());

fn asked() -> MutexGuard<'static, Vec<Asked<LevelRef>>> {
    ASKED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One tick of a part of `level`, with the worktables that are `held`: takes out the screens that are due in it.
fn due<L: PartialEq>(
    asked: &mut Vec<Asked<L>>,
    level: &L,
    held: impl Fn([i32; 3]) -> bool,
) -> Vec<Asked<L>> {
    let ours = |ask: &mut Asked<L>| {
        let here = ask.level == *level && held(ask.pos);
        let due = here && ask.wait == 0;
        if here {
            ask.wait = ask.wait.saturating_sub(1);
        }
        due
    };
    asked.extract_if(.., ours).collect()
}

/// `level_tick_post` on a server: opens the worktables made a moment ago.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let level = game.level;
    // Opening calls other hooks: the lock is not held over it.
    let due = due(&mut asked(), &level, |pos| {
        level.is_loaded(&*game.host, pos)
    });
    for Asked { pos, player, .. } in due {
        if game.native_block(pos) == BLOCK
            && let Some(who) = game.host.player(player)
            && game.open_menu(pos, who)
        {
            OPEN.edit(level, pos, |open| open.viewers.opened(player));
        }
    }
}

/// What a click with a wand does to the player and to the worktable just made.
trait Laying {
    fn empty_hand(&mut self) -> bool;
    /// Lays the wand on the worktable, or gives it back.
    fn lay_wand(&mut self);
    fn is_sneaking(&self) -> bool;
    fn ask_screen(&mut self);
}

/// The original lets the click go on to the block, which opens for all but a sneaking player.
fn lay(click: &mut impl Laying) {
    // Out of the hand first: a refusal must not double the wand.
    if !click.empty_hand() {
        return;
    }
    click.lay_wand();
    if !click.is_sneaking() {
        click.ask_screen();
    }
}

struct Clicked<'a, 'h> {
    game: &'a mut Game<'h>,
    wand: &'a ItemStack,
    pos: [i32; 3],
    player: u128,
    living: LivingRef,
    hand: EquipmentSlot,
}

impl Laying for Clicked<'_, '_> {
    fn empty_hand(&mut self) -> bool {
        let emptied = self.living.set_equipment(self.game.host, self.hand, None);
        if let Err(error) = &emptied {
            log::error!("a wand was not laid on its worktable: {error:?}");
        }
        emptied.is_ok()
    }

    fn lay_wand(&mut self) {
        let wand = Some(self.wand.clone());
        if !self.game.set_item_slot(self.pos, WAND as u32, wand) {
            let wand = self.game.stack(self.wand);
            self.game.give(&wand);
        }
    }

    fn is_sneaking(&self) -> bool {
        self.game.is_sneaking()
    }

    fn ask_screen(&mut self) {
        asked().push(Asked {
            level: self.game.level,
            pos: self.pos,
            player: self.player,
            wait: SCREEN_DELAY,
        });
    }
}

/// None when the table was not changed.
fn make_worktable(
    host: &mut dyn ServerHost,
    wand: &ItemStack,
    click: &BlockClick<'_>,
) -> Option<()> {
    let level = host.level(click.dimension.key().id())?;
    let mut game = Game::at(host, level).with_player(click.player, None);
    let pos = click.pos;
    if game.native_block(pos) != TABLE {
        return None;
    }
    let player = game.host.player(click.player)?;
    let living = game.host.living(player.entity())?;
    if !game.set_block(pos, BLOCK) {
        return None;
    }
    let hand = match click.hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    lay(&mut Clicked {
        game: &mut game,
        wand,
        pos,
        player: click.player,
        living,
        hand,
    });
    let (sound, volume, pitch) = WAND_SOUND;
    let centre = pos.map(|at| f64::from(at) + 0.5);
    game.play_sound(sound, centre, volume, pitch);
    Some(())
}

#[mod_api::horizon_part]
impl ItemPart for OnTable {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        make_worktable(host, event.stack, event.click).map(|()| InteractionResult::SuccessServer)
    }

    /// Ends the click on the client too, so that the off hand is not used after it.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        let block = host.level(host.dimension())?.block(&*host, event.pos)?;
        (block.id(&*host) == TABLE).then_some(InteractionResult::Success)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Hands {
        held: Option<&'static str>,
        table: Option<&'static str>,
        stuck: bool,
        sneaking: bool,
        asked: bool,
    }

    impl Laying for Hands {
        fn empty_hand(&mut self) -> bool {
            if !self.stuck {
                self.held = None;
            }
            !self.stuck
        }

        fn lay_wand(&mut self) {
            self.table = Some("wand");
        }

        fn is_sneaking(&self) -> bool {
            self.sneaking
        }

        fn ask_screen(&mut self) {
            self.asked = true;
        }
    }

    #[test]
    fn a_wand_on_a_table_leaves_the_hand_and_asks_for_the_screen() {
        let laid = |stuck, sneaking| {
            let mut hands = Hands {
                held: Some("wand"),
                table: None,
                stuck,
                sneaking,
                asked: false,
            };
            lay(&mut hands);
            (hands.held, hands.table, hands.asked)
        };
        assert_eq!(laid(false, false), (None, Some("wand"), true));
        assert_eq!(laid(false, true), (None, Some("wand"), false));
        // Never two wands.
        assert_eq!(laid(true, false), (Some("wand"), None, false));
    }

    #[test]
    fn the_screen_opens_once_after_the_client_has_the_block() {
        let ask = |level, player| Asked {
            level,
            pos: [0; 3],
            player,
            wait: SCREEN_DELAY,
        };
        let mut asked = vec![ask("here", 1), ask("nether", 2)];
        // A part of the level without the table is not one of its ticks.
        for _ in 0..=SCREEN_DELAY {
            assert!(due(&mut asked, &"here", |_| false).is_empty());
        }
        let mut opened = |level| -> Vec<u128> {
            let due = due(&mut asked, &level, |_| true);
            due.into_iter().map(|ask| ask.player).collect()
        };
        for _ in 0..SCREEN_DELAY {
            assert!(opened("here").is_empty());
        }
        assert_eq!(opened("here"), [1]);
        assert!(opened("here").is_empty());
        // Another level's ticks do not count.
        assert!(opened("nether").is_empty());
    }

    #[test]
    fn no_side_reaches_the_slots() {
        let own = slots(BLOCK);
        assert_eq!(own.slots, SLOTS);
        assert!(own.faces.iter().all(Vec::is_empty));
        assert!(own.inputs.is_empty() && own.outputs.is_empty());
        assert_eq!(own.menu.as_deref(), Some(BLOCK));
    }

    #[test]
    fn the_menu_file_has_these_slots() {
        let file =
            include_str!("../../../../content/data/thaumrust_3/horizon/menu/arcane_worktable.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        assert_eq!(file["slots"], SLOTS);
        assert_eq!(file["results"], serde_json::json!([OUTPUT]));
    }
}
