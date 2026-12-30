//! The infusion altar: its slots and menu, the result for who looks into it, paying with vis and aspects, and the
//! wand that charges on it. Only the north-west part has contents and ticks; the others open its menu.
//!
//! It works as `arcane_worktable`: the result is made each tick while someone looks, `menu_slot_pickup` lets it go
//! only while the slots are still those it was made from, and `menu_slot_take` pays. New here are the sources
//! (`infusion_altar_sources`): looked for again when the grid changes, kept in the block entity for the clients.

use mod_api::*;
use rekkit_hooks::game::Stack;
use rekkit_hooks::{Game, bridge, machine};
use tc::aspects::list::AspectList;
use tc::aspects::table::Facts;
use tc::infusion_altar::sources::{Sources, in_use};
use tc::infusion_altar::structure::ALTAR;
use tc::infusion_altar::{
    GRID, INVENTORY, Infusion, OUTPUT, Offer, SCREEN, SLOTS, WAND, WAND_KEY, accepts, choose,
    places,
};
use tc::items::wand_vis::CastingWand;
use tc::recipes::book::grid_item;
use tc::recipes::grid::CraftGrid;

use super::infusion_altar_sources as sources;
use super::infusion_altar_structure::{first, throw_out};
use super::wand_table::{Items, Made, Tables, charge_wand, consume, put, shift_click, slots};
use crate::glue::aspect_table::GameFacts;
use crate::glue::items::casting_wand;
use crate::glue::{recipe_types, research};

const PICTURE: &str = "thaumrust_3:gui/gui_infusionworkbench";

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(ALTAR);
    r.block_part(block, Opened);
    let entity = r.block_entity_type("infusion_altar");
    let entity = entity.blocks(&["infusion_altar"]).build();
    if let Err(error) = r.block_entity_part(&entity, AltarEntity) {
        log::error!("{ALTAR}: {error:?}");
    }
    r.block_container(&block, slots(ALTAR));
    // `pre_remove_side_effects` drops what is in it, without the result.
    r.block_container_keeps_contents(&block);
    r.menu_part(ALTAR, AltarMenu);
}

/// What an altar somebody looks into remembers beside the rest. It is known by its north-west part.
#[derive(Default)]
struct Looked {
    /// The grid the sources were last looked for with; None before the first time.
    searched: Option<Items>,
    /// What the shown result is paid from.
    sources: Sources,
}

static OPEN: Tables<Looked> = Tables::new();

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
}

/// The result of the slots for this player (`ContainerInfusionWorkbench#a`).
fn offer(
    game: &mut Game,
    items: &[Option<ItemStack>],
    sources: &Sources,
    player: u128,
) -> Option<Offer<Made>> {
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
    let list = research::list(host);
    let wand = items[WAND]
        .as_ref()
        .filter(|wand| CastingWand::from_id(&wand.item().id(host)).is_some());
    let creative = who.is_creative(host) == Some(true);

    let mut craft = CraftGrid::default();
    for (cell, stack) in craft.cells.iter_mut().zip(&cells) {
        *cell = stack.as_ref().map(|stack| grid_item(&bridge::stack(stack)));
    }
    let facts = GameFacts(host);
    let book = recipe_types::server_book(host);
    let is_complete = |key: &str| known.is_complete(&list, key);
    let in_tag = |item: &str, tag: &str| facts.in_tag(item, tag);
    let made = |output| {
        let output = game.engine(&bridge::engine_stack(output))?;
        let kept = grid.iter().map(|cell| {
            let kept = host.item_crafting_remainder(cell.as_ref()?)?;
            Some(game.stack(&kept))
        });
        let kept = kept.collect();
        Some(Made { output, kept })
    };
    let cost = |vis| casting_wand::cost(host, who, i32::try_from(vis).unwrap_or(i32::MAX));
    choose(
        vanilla,
        wand.map(casting_wand::vis),
        creative,
        sources,
        || {
            let recipe = book.find_arcane(&craft, is_complete, in_tag)?;
            Some((made(&recipe.output)?, cost(recipe.vis)))
        },
        || {
            let recipe = book.find_infusion(&craft, is_complete, in_tag)?;
            Some(Infusion {
                made: made(&recipe.output)?,
                cost: cost(recipe.vis),
                aspects: recipe.aspects.clone(),
            })
        },
    )
}

/// Takes the aspects of one craft from the sources `found` links, and looks again who holds most now. As in the
/// original, a source that went or ran low since the last search does not stop the craft.
fn pay_aspects(game: &mut Game, pos: [i32; 3], found: &mut Sources, aspects: &AspectList) {
    if aspects.is_empty() {
        return;
    }
    sources::take(game, found, aspects);
    *found = sources::find(game, pos);
}

/// Puts the right result into the output, none if nobody looks, and remembers what it is paid from.
fn refresh(game: &mut Game, pos: [i32; 3], items: &mut [Option<ItemStack>], sources: &Sources) {
    OPEN.edit(game.level, pos, |open| open.own.sources = sources.clone());
    OPEN.refresh(game, pos, items, |game, items, player| {
        offer(game, items, sources, player).map(|offer| offer.made.output)
    });
}

/// Crafts while `offer` has the same kind of result as at first and `craft` can: at most once for each item a cell
/// can hold.
fn repeat<S, K: PartialEq + Copy, O>(
    table: &mut S,
    offer: impl Fn(&mut S) -> Option<(K, O)>,
    craft: impl Fn(&mut S, O) -> bool,
) {
    const MOST: usize = 64;
    let mut first = None;
    for _ in 0..MOST {
        let Some((kind, offered)) = offer(table) else {
            return;
        };
        if *first.get_or_insert(kind) != kind || !craft(table, offered) {
            return;
        }
    }
}

/// A shift-click on the result. As in the original, the first craft is paid from the sources `found` links, even if
/// one ran low since the search; each later one from the search in `pay_aspects`.
fn craft_all(
    game: &mut Game,
    pos: [i32; 3],
    player: PlayerRef,
    order: &[u32],
    items: &mut [Option<ItemStack>],
    found: &mut Sources,
) {
    repeat(
        &mut (game, items, found),
        |(game, items, found)| {
            let offered = offer(game, items, found, player.uuid())?;
            Some((offered.made.output.item(), offered))
        },
        |(game, items, found), offered| {
            if put(game, player, order, &offered.made.output, true) > 0 {
                return false;
            }
            pay_aspects(game, pos, found, &offered.aspects);
            consume(game, items, offered.wand_left, offered.made.kept);
            true
        },
    );
}

/// `menu_slot_take`: a player took the result. The block's slots are written back already.
pub fn taken(host: &mut dyn ServerHost, event: &MenuSlotTakeEvent<'_>) {
    if event.menu != ALTAR || usize::try_from(event.slot) != Ok(OUTPUT) {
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
    // Those the result was shown for; the next tick writes the new ones into the block entity.
    let mut found = OPEN.edit(level, pos, |open| open.own.sources.clone());
    match offer(&mut game, &items, &found, event.player) {
        Some(offer) if offer.made.output.item() == event.taken.item() => {
            pay_aspects(&mut game, pos, &mut found, &offer.aspects);
            consume(&mut game, &mut items, offer.wand_left, offer.made.kept);
            // The original gives the whole result, whatever the click asked for.
            if let Some(rest) = event.left {
                let rest = game.stack(rest);
                game.give(&rest);
            }
        }
        _ => log::error!("{ALTAR}: a result was taken that its slots do not make"),
    }
    refresh(&mut game, pos, &mut items, &found);
    for (slot, (new, old)) in (0u32..).zip(items.into_iter().zip(before)) {
        if new != old && !game.set_item_slot(pos, slot, new) {
            log::error!("{ALTAR}: slot {slot} was not changed");
        }
    }
    game.sync(pos);
}

struct Opened;

#[mod_api::horizon_part]
impl BlockPart for Opened {
    /// Opens the north-west part, whichever was clicked. Always answers: else the engine would open the clicked one,
    /// for a sneaking player too.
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
        let Some(pos) = first(&*host, level, click.pos) else {
            return Some(InteractionResult::Fail);
        };
        if Game::at(host, level).open_menu(pos, player) {
            // `closed` has heard of the menu this one replaced by now.
            OPEN.edit(level, pos, |open| open.viewers.opened(click.player));
        }
        Some(InteractionResult::SuccessServer)
    }
}

struct AltarEntity;

#[mod_api::horizon_part]
impl BlockPart for AltarEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for AltarEntity {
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
        // The engine does not say which part it asks `block_entity_ticks` for, so all four tick.
        if first(&*game.host, level, pos) != Some(pos) {
            return;
        }

        let seen = OPEN.take_seen(&game, pos);

        let mut items = event.entity.items.clone();
        items.resize(SLOTS, None);
        let used = in_use(items[WAND].as_ref(), &items[GRID]);
        let (clicks, new_grid) = OPEN.edit(level, pos, |open| {
            for player in seen {
                open.viewers.seen(player);
            }
            // Unused, it does not look; the first use after that does.
            let grid = used.then(|| items[GRID].to_vec());
            let new_grid = !open.viewers.is_empty() && grid.is_some() && open.own.searched != grid;
            open.own.searched = grid;
            (std::mem::take(&mut open.clicks), new_grid)
        });

        if let Some(wand) = &mut items[WAND] {
            charge_wand(&mut game, pos, wand);
        }
        let before = sources::load(&event.entity.nbt);
        let mut found = before.clone();
        if new_grid {
            found = sources::find(&mut game, pos);
        }
        for click in clicks {
            shift_click(&mut game, &mut items, click, |game, who, order, items| {
                craft_all(game, pos, who, order, items, &mut found);
            });
        }
        // After the clicks: they were on the result of the sources linked till now.
        if !new_grid {
            sources::tick(&mut game, pos, used, &mut found);
        }
        refresh(&mut game, pos, &mut items, &found);

        let wand = items[WAND].as_ref().map(|wand| game.item_id(wand.item()));
        let mut changed = machine::put(&mut event.entity.nbt, WAND_KEY, &wand);
        if found != before {
            sources::store(&mut event.entity.nbt, &found);
            changed = true;
        }
        if items != event.entity.items {
            event.entity.items = items;
            changed = true;
        }
        if changed {
            *event.reply = BlockEntityTickReply::Changed;
            game.sync(pos);
        }
    }

    /// The sources and the wand, for the screen and for what is drawn over the altar.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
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
        throw_out(event);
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

    /// The panel. The texts, the aspects and the dim result are `infusion_altar_screen`'s.
    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let [x, y] = event.origin;
        let [width, height] = SCREEN;
        let part = [0.0, 0.0, width, height];
        event
            .draw
            .sprite(PICTURE, part, [x, y, width, height], None);
        super::infusion_altar_screen::draw(host, event);
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        super::infusion_altar_screen::tooltip(host, event);
    }
}

struct AltarMenu;

#[mod_api::horizon_part]
impl MenuPart for AltarMenu {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_side_reaches_the_slots() {
        let own = slots(ALTAR);
        assert_eq!(own.slots, SLOTS);
        assert!(own.faces.iter().all(Vec::is_empty));
        assert!(own.inputs.is_empty() && own.outputs.is_empty());
        assert_eq!(own.menu.as_deref(), Some(ALTAR));
    }

    /// An altar whose crafts cost 10 of a source.
    struct Altar {
        /// What the last search found in the source, and what is in it now.
        linked: u32,
        holds: u32,
        crafts: u32,
    }

    /// How often a shift-click crafts.
    fn shift_clicked(linked: u32, holds: u32) -> u32 {
        let mut altar = Altar {
            linked,
            holds,
            crafts: 0,
        };
        repeat(
            &mut altar,
            |altar| (altar.linked >= 10).then_some(("result", ())),
            |altar, ()| {
                altar.holds = altar.holds.checked_sub(10).unwrap_or(altar.holds);
                altar.linked = altar.holds;
                altar.crafts += 1;
                true
            },
        );
        altar.crafts
    }

    #[test]
    fn a_shift_click_uses_the_linked_sources_first_and_searches_after_each_craft() {
        assert_eq!(shift_clicked(30, 30), 3);
        // It ran low since the search: the first craft goes through, as with a normal click.
        assert_eq!(shift_clicked(30, 5), 1);
        assert_eq!(shift_clicked(5, 30), 0);
        assert_eq!(shift_clicked(1000, 1000), 64);
    }

    #[test]
    fn a_shift_click_stops_at_another_result_or_when_nothing_fits() {
        let mut crafts = 0;
        let craft = |crafts: &mut i32, ()| {
            *crafts += 1;
            *crafts < 5
        };
        repeat(&mut crafts, |crafts| Some((*crafts < 3, ())), craft);
        assert_eq!(crafts, 3);
        repeat(&mut crafts, |_| Some(((), ())), craft);
        assert_eq!(crafts, 5);
    }

    #[test]
    fn the_menu_file_has_these_slots() {
        let file =
            include_str!("../../../../content/data/thaumrust_3/horizon/menu/infusion_altar.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        assert_eq!(file["slots"], SLOTS);
        assert_eq!(file["results"], serde_json::json!([OUTPUT]));
    }
}
