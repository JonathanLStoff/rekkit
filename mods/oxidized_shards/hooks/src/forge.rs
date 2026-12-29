//! The soul forge's block: its tick, its slots, its recipes and the shift-click of its menu.
//!
//! The rules of a tick are `souls::forge`'s. The menu `oxidized_shards:soul_forge` is content, its
//! screen is `forge_screen`'s.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_hooks::{Entity, Game, bridge};
use souls::forge::{FUEL, FUEL_ITEM, Forge, INPUT, OUTPUT, SLOTS, Smelt};

use crate::forge_screen;

const NAME: &str = "soul_forge";
/// The block, its block entity, its menu and its recipe type.
pub const ID: &str = "oxidized_shards:soul_forge";

/// The menu's data slots, in order.
pub const DATA_FUEL: usize = 0;
pub const DATA_FUEL_TOTAL: usize = 1;
pub const DATA_PROGRESS: usize = 2;
pub const DATA_TIME: usize = 3;

/// The menu's slots after the forge's own: the player's 27 main slots, then the hotbar.
const MAIN: Range<usize> = SLOTS..SLOTS + 27;
const HOTBAR: Range<usize> = MAIN.end..MAIN.end + 9;

/// The most the forge and the player's inventory hold in a slot.
const SLOT_LIMIT: u32 = 64;

/// Ticks after which a shift-click that no tick of its forge took is forgotten.
const CLICK_LIFE: i64 = 2;

/// One recipe of the forge: the items it takes, and what it does with one.
struct Recipe {
    inputs: HashSet<String>,
    smelt: Smelt,
}

/// The recipes in force; `None` until a forge asks for them.
static RECIPES: Mutex<Option<Arc<[Recipe]>>> = Mutex::new(None);

/// A shift-click waiting for its forge's tick.
struct Click {
    dimension: DimensionKey,
    pos: [i32; 3],
    player: u128,
    /// The menu's slot, and what it held.
    slot: usize,
    held: ItemStack,
    time: i64,
}

/// `menu_quick_move` cannot leave the clicked slot empty (a stack is never 0), so a whole stack
/// moved there would also stay behind. The click is only noted; the forge's tick moves it.
static CLICKS: Mutex<Vec<Click>> = Mutex::new(Vec::new());

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The data packs were read, for a new world or by `/reload`: the recipes are read again when a
/// forge next needs them.
pub fn tags_updated(_: HostSide, event: &TagsUpdatedEvent) {
    if matches!(event.cause, TagsUpdateCause::ServerDataLoad { .. }) {
        *lock(&RECIPES) = None;
        lock(&CLICKS).clear();
    }
}

/// The recipes in force, from the cache or the engine's table.
fn recipes(game: &Game) -> Arc<[Recipe]> {
    let mut cache = lock(&RECIPES);
    if let Some(known) = &*cache {
        return known.clone();
    }
    let mut read = Vec::new();
    for recipe in game.host.recipes_of_type(ID).iter() {
        match parse(game, recipe) {
            Some(recipe) => read.push(recipe),
            None => log::warn!("{ID}: recipe {} cannot be read, skipped", recipe.id),
        }
    }
    let read: Arc<[Recipe]> = read.into();
    *cache = Some(read.clone());
    read
}

fn parse(game: &Game, recipe: &mod_api::Recipe) -> Option<Recipe> {
    let part = |name: &str| recipe.json.get(name).map(ToString::to_string);
    let inputs = game.host.recipe_ingredient(&part("ingredient")?).ok()??;
    let output = game.host.recipe_result(&part("result")?).ok()??;
    let ticks = recipe.json.get("time")?.as_u64()?;
    Some(Recipe {
        inputs: inputs.items,
        smelt: Smelt {
            output: bridge::stack(&game.stack(&output)),
            ticks: u32::try_from(ticks).ok()?,
        },
    })
}

/// Which of a menu slot's stacks go where: the slots tried, and whether from the last one back.
/// `ContainerSoulForge#b`, which asked only for a vanilla furnace's items and fuels.
fn route(slot: usize, smelts: bool, burns: bool) -> (Range<usize>, bool) {
    if slot == OUTPUT {
        (MAIN.start..HOTBAR.end, true)
    } else if slot < SLOTS {
        (MAIN.start..HOTBAR.end, false)
    } else if smelts {
        (INPUT..INPUT + 1, false)
    } else if burns {
        (FUEL..FUEL + 1, false)
    } else if MAIN.contains(&slot) {
        (HOTBAR, false)
    } else {
        (MAIN, false)
    }
}

/// What a slot is to a stack that looks for a place.
#[derive(Clone, Copy)]
enum Place {
    Empty,
    /// Holds this many of the same.
    Alike(u32),
    Other,
}

/// Shares `count` out over `places`, first onto what is alike, then into the first empty one:
/// the place and how many it gets.
fn deal(mut count: u32, most: u32, places: &[Place]) -> Vec<(usize, u32)> {
    let mut out = Vec::new();
    for (index, place) in places.iter().enumerate() {
        if let Place::Alike(held) = place {
            let taken = most.saturating_sub(*held).min(count);
            if taken > 0 {
                out.push((index, taken));
                count -= taken;
            }
        }
    }
    for (index, place) in places.iter().enumerate() {
        if count > 0 && matches!(place, Place::Empty) {
            let taken = most.min(count);
            out.push((index, taken));
            count -= taken;
        }
    }
    out
}

/// The slot of the player's inventory behind a menu slot from `MAIN` on.
fn player_slot(slot: usize) -> usize {
    if slot < HOTBAR.start {
        slot - MAIN.start + 9
    } else {
        slot - HOTBAR.start
    }
}

/// Whether it goes to the input slot, and whether to the fuel slot: what the forge itself takes, and
/// what a vanilla furnace does, as in the original.
fn uses(game: &Game, stack: &ItemStack) -> (bool, bool) {
    let seen = game.stack(stack);
    let forged = recipes(game)
        .iter()
        .any(|recipe| recipe.inputs.contains(seen.item.as_str()));
    let burns = game.host.item_burn_time(stack.item());
    (
        forged || game.smelt(&seen).is_some(),
        seen.item == FUEL_ITEM || burns.is_some_and(|ticks| ticks > 0),
    )
}

/// Moves what was shift-clicked, all or nothing; true if one of the forge's slots changed.
fn quick_move(game: &mut Game, items: &mut [Option<ItemStack>], click: &Click) -> bool {
    let Some(player) = game.host.player(click.player) else {
        return false;
    };
    let Some(carried) = player.inventory_slots(&*game.host) else {
        return false;
    };
    // The whole menu, in its own order.
    let mut slots = items.to_vec();
    slots.resize(HOTBAR.end, None);
    for (slot, held) in slots.iter_mut().enumerate().skip(MAIN.start) {
        let index = player_slot(slot);
        let found = carried.iter().find(|(at, _)| *at as usize == index);
        *held = found.map(|(_, stack)| stack.clone());
    }
    let Some(stack) = slots.get(click.slot).cloned().flatten() else {
        return false;
    };
    if !stack.is_stackable_with(&click.held) {
        return false;
    }

    let (smelts, burns) = uses(game, &stack);
    let (range, back) = route(click.slot, smelts, burns);
    let targets: Vec<usize> = if back {
        range.rev().collect()
    } else {
        range.collect()
    };
    let places: Vec<Place> = targets
        .iter()
        .map(|&slot| match &slots[slot] {
            None => Place::Empty,
            Some(held) if held.is_stackable_with(&stack) => Place::Alike(held.count()),
            Some(_) => Place::Other,
        })
        .collect();
    let most = game.host.max_stack_size(stack.item()).unwrap_or(1);
    let shares = deal(stack.count(), most.min(SLOT_LIMIT), &places);
    if shares.is_empty() {
        return false;
    }

    let mut touched = vec![click.slot];
    let mut left = Some(stack.clone());
    for (index, count) in shares {
        let slot = targets[index];
        let held = slots[slot].as_ref().map_or(0, ItemStack::count);
        let mut grown = stack.clone();
        if grown.set_count(held + count).is_err() {
            return false;
        }
        slots[slot] = Some(grown);
        left = left.and_then(|stack| stack.shrink(count));
        touched.push(slot);
    }
    slots[click.slot] = left;

    let written = game.host.transaction(|host, _| {
        for &slot in touched.iter().filter(|slot| **slot >= SLOTS) {
            let index = player_slot(slot) as u32;
            player.set_inventory_slot(host, index, slots[slot].clone())?;
        }
        Ok::<(), PlayerDataRefusal>(())
    });
    if written.is_err() {
        return false;
    }
    let mut changed = false;
    for (slot, held) in items.iter_mut().enumerate() {
        if touched.contains(&slot) {
            *held = slots[slot].take();
            changed = true;
        }
    }
    changed
}

/// The clicks waiting for the forge at `pos`, oldest first.
fn clicks_at(game: &Game, pos: [i32; 3]) -> Vec<Click> {
    let mut waiting = lock(&CLICKS);
    if waiting.is_empty() {
        return Vec::new();
    }
    let dimension = game.level.dimension();
    let now = game.game_time();
    let (mine, others) = std::mem::take(&mut *waiting)
        .into_iter()
        .filter(|click| (0..=CLICK_LIFE).contains(&(now - click.time)))
        .partition(|click| click.pos == pos && click.dimension == dimension);
    *waiting = others;
    mine
}

/// Runs one tick: the block's `lit` after it. That is the forge's own rule, not whether fuel is
/// left, so the front stays lit between two essences.
fn advance(forge: &mut Forge, smelt: Option<&Smelt>) -> &'static str {
    forge.tick(smelt);
    if forge.is_lit() { "true" } else { "false" }
}

/// The forge's block entity.
struct SoulForge;

#[mod_api::horizon_part]
impl BlockPart for SoulForge {}

#[mod_api::horizon_part]
impl BlockEntityPart for SoulForge {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        // Numbers, as the original saved them: what is written later keeps their type.
        let mut nbt = Compound::default();
        for name in [
            "burnTime",
            "cookTime",
            "currentItemBurnTime",
            "itemCookTime",
        ] {
            nbt.insert(name.into(), Tag::Short(0));
        }
        Some(nbt)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut moved = false;
        for click in clicks_at(&game, pos) {
            moved |= quick_move(&mut game, &mut event.entity.items, &click);
        }

        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let before = bridge::entity(&game, &entity);
        let mut forge = Forge::load(&before);
        let recipes = recipes(&game);
        let smelt = forge.inventory.slots[INPUT].as_ref().and_then(|input| {
            let takes = |recipe: &&Recipe| recipe.inputs.contains(input.item_id.as_str());
            recipes.iter().find(takes).map(|recipe| &recipe.smelt)
        });
        let lit = advance(&mut forge, smelt);
        game.native_set_block_property(pos, "lit", lit);

        let mut after = before.clone();
        forge.save(&mut after);
        let gauges = [
            (DATA_FUEL, forge.fuel),
            (DATA_FUEL_TOTAL, forge.fuel_total),
            (DATA_PROGRESS, forge.progress),
            (DATA_TIME, forge.input_time),
        ];
        after.data = vec![0; gauges.len()];
        for (slot, value) in gauges {
            after.data[slot] = i32::try_from(value).unwrap_or(i32::MAX);
        }
        if !moved && after == before {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        bridge::store(&game, &before, &after, &mut entity);
        *event.entity = (*entity).clone();
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(forge_screen::screen())
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        forge_screen::draw(event);
    }

    fn menu_quick_move(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveEvent<'_>,
    ) -> Flow {
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let Some(game) = Game::new(host) else {
            return Flow::Continue;
        };
        lock(&CLICKS).push(Click {
            dimension: game.level.dimension(),
            pos: event.pos,
            player: player.uuid(),
            slot: event.slot,
            held: event.stack.clone(),
            time: game.game_time(),
        });
        // Taken with nothing moved yet: the slot keeps its stack until the tick.
        Flow::Cancel
    }
}

/// Attaches this module's parts.
pub fn register(r: &mut dyn Registrar) {
    // Without its type and serializer the game skips every recipe file of the forge.
    r.register_recipe_type(ID);
    r.register_raw_recipe_serializer(ID, ID);
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    if let Err(error) = r.block_entity_part(&entity, SoulForge) {
        log::error!("{ID}: {error:?}");
    }
    let block = r.block_key(ID);
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(ID.to_string()),
            inputs: all.clone(),
            outputs: all.clone(),
            faces: std::array::from_fn(|_| all.clone()),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shift_click_goes_to_the_slot_that_uses_it() {
        assert_eq!(route(OUTPUT, true, true), (3..39, true));
        assert_eq!(route(INPUT, true, false), (3..39, false));
        assert_eq!(route(FUEL, false, true), (3..39, false));
        // what is smelted goes to the input, also when it burns
        assert_eq!(route(3, true, true), (0..1, false));
        assert_eq!(route(38, false, true), (1..2, false));
        assert_eq!(route(29, false, false), (30..39, false));
        assert_eq!(route(30, false, false), (3..30, false));
    }

    #[test]
    fn the_menu_s_slots_are_the_player_s() {
        let slots = [3, 29, 30, 38].map(player_slot);
        assert_eq!(slots, [9, 35, 0, 8]);
    }

    /// The block's `lit` on each tick of 9 ore over this much essence, saved and loaded between
    /// ticks as the block entity is.
    fn fronts(essence: u32) -> Vec<&'static str> {
        use rekkit_core::inventory::ItemStack;

        let smelt = Smelt {
            output: ItemStack::new("oxidized_shards:corrupted_fragment", 3),
            ticks: 200,
        };
        let mut forge = Forge::default();
        forge.inventory.slots[INPUT] = Some(ItemStack::new("minecraft:iron_ore", 9));
        forge.inventory.slots[FUEL] = Some(ItemStack::new(souls::forge::FUEL_ITEM, essence));
        let mut saved = Default::default();
        (0..1700)
            .map(|_| {
                let lit = advance(&mut forge, Some(&smelt));
                forge.save(&mut saved);
                forge = Forge::load(&saved);
                lit
            })
            .collect()
    }

    #[test]
    fn the_front_stays_lit_between_two_essences() {
        assert!(fronts(2).iter().all(|lit| *lit == "true"));
        // The last essence ends in tick 1601 as it finishes a smelt; dark from the next.
        let last = fronts(1);
        assert!(last[..1601].iter().all(|lit| *lit == "true"));
        assert!(last[1601..].iter().all(|lit| *lit == "false"));
    }

    #[test]
    fn a_stack_tops_up_its_like_before_it_takes_an_empty_slot() {
        let places = [Place::Empty, Place::Other, Place::Alike(60)];
        assert_eq!(deal(10, 64, &places), [(2, 4), (0, 6)]);
        assert_eq!(deal(4, 64, &places), [(2, 4)]);
        assert_eq!(deal(5, 64, &[Place::Alike(64), Place::Other]), []);
        assert_eq!(deal(1, 1, &[Place::Alike(1), Place::Empty]), [(1, 1)]);
    }
}
