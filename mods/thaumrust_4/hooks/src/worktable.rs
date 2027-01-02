use crate::knowledge;
use crate::recipes;
use crate::stack;
use crate::wand;
use crate::worktable_screen as screen;
use mod_api::*;
use rekkit_hooks::{Entity, Game, Stack};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{LazyLock, Mutex};
use tc::arcane::{Grid, cost, find};
use tc::aspect::AspectList;
use tc::wand::Wand;

pub const TABLE: &str = "thaumrust_4:table";
pub const BLOCK: &str = "thaumrust_4:arcane_worktable";
const SLOTS: usize = 11;
pub const RESULT: usize = 0;
pub const WAND: usize = 1;
pub const GRID: Range<usize> = 2..11;
pub const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];

type Slots = Vec<Option<ItemStack>>;

#[derive(Default)]
struct View {
    player: u128,
    offered: Option<Slots>,
}

static VIEWS: LazyLock<Mutex<HashMap<[i32; 3], View>>> = LazyLock::new(Mutex::default);

struct Offer {
    made: Stack,
    price: AspectList,
    arcane: bool,
    kept: Vec<Option<Stack>>,
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(BLOCK, SlotRules);
    let entity = r
        .block_entity_type("arcane_worktable")
        .blocks(&["arcane_worktable"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Worktable) {
        log::error!("{BLOCK}: {error:?}");
    }
    let block = r.block_key(BLOCK);
    r.block_container(&block, container());
    r.block_part(block, Click);
    let table = r.block_key(TABLE);
    r.block_part(table, Table);
}

fn container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        menu: Some(BLOCK.into()),
        inputs: vec![WAND],
        outputs: vec![WAND],
        faces: std::array::from_fn(|_| vec![WAND]),
    }
}

fn is_wand(stack: &ItemStack) -> bool {
    stack::read::<Wand>(stack, "wand")
        .is_some_and(|wand| !wand.rod_data().is_some_and(|rod| rod.staff))
}

fn wand_in(items: &[Option<ItemStack>]) -> Option<Wand> {
    items[WAND]
        .as_ref()
        .and_then(|stack| stack::read::<Wand>(stack, "wand"))
        .filter(|wand| !wand.rod_data().is_some_and(|rod| rod.staff))
}

fn wand_store(items: &mut [Option<ItemStack>], wand: &Wand) {
    if let Some(stack) = items[WAND].as_mut() {
        stack::write(stack, "wand", wand);
    }
}

pub(crate) fn is_match(host: &dyn Host, want: &str, item: &str) -> bool {
    let Some(tag) = want.strip_prefix('#') else {
        return want == item;
    };
    let tags = host.tags();
    let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
    Identifier::parse(item)
        .ok()
        .and_then(|id| host.item_key(&id))
        .zip(key)
        .and_then(|(item, key)| tags.is_in_tag(item, key))
        == Some(true)
}

fn offer(host: &mut dyn ServerHost, items: &[Option<ItemStack>], player: u128) -> Option<Offer> {
    let grid: Grid = std::array::from_fn(|i| {
        items[GRID.start + i]
            .as_ref()
            .map(|stack| stack.item().id(&*host).to_string())
    });
    if grid.iter().all(Option::is_none) {
        return None;
    }
    let read = &*host;
    let arcane = find(
        recipes::arcane(),
        &grid,
        &|key| knowledge::knows(player, key),
        &|want, item| is_match(read, want, item),
    );
    if let Some(recipe) = arcane {
        return Some(Offer {
            made: Stack {
                item: recipe.result.id.clone(),
                count: recipe.result.count.max(1) as u32,
                damage: 0,
                extra: None,
            },
            price: cost(recipe),
            arcane: true,
            kept: Vec::new(),
        });
    }
    let game = Game::new(host)?;
    let cells: Vec<Option<Stack>> = items[GRID]
        .iter()
        .map(|cell| cell.as_ref().map(|stack| game.stack(stack)))
        .collect();
    let (made, kept) = game.craft(&cells)?;
    Some(Offer {
        made,
        price: AspectList::new(),
        arcane: false,
        kept,
    })
}

fn hundredths(price: &AspectList) -> AspectList {
    let mut list = AspectList::new();
    for (tag, amount) in price.iter() {
        list.add(tag, amount * 100);
    }
    list
}

fn payable(wand: Option<&Wand>, offer: &Offer, discount: tc::wand::Discount) -> bool {
    !offer.arcane || wand.is_some_and(|wand| wand.can_pay(&hundredths(&offer.price), discount))
}

fn tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut Entity) {
    entity.items[RESULT] = None;
    let player = VIEWS
        .lock()
        .ok()
        .and_then(|v| v.get(&pos).map(|v| v.player));
    let Some(player) = player else {
        entity.data = vec![0; 12];
        return;
    };
    let discount = wand::discount(host, player);
    let wand = wand_in(&entity.items);
    let offer = offer(host, &entity.items, player);
    if let Some(offer) = offer
        .as_ref()
        .filter(|o| payable(wand.as_ref(), o, discount))
    {
        entity.items[RESULT] = Game::new(host).and_then(|game| game.engine(&offer.made));
    }
    if let Some(view) = VIEWS.lock().ok().as_mut().and_then(|v| v.get_mut(&pos)) {
        view.offered = entity.items[RESULT].is_some().then(|| entity.items.clone());
    }
    let price = offer.map(|o| hundredths(&o.price)).unwrap_or_default();
    let need = wand
        .as_ref()
        .map_or(price.clone(), |wand| wand.price(&price, discount));
    let have = wand.map_or([0; 6], |wand| wand.vis);
    entity.data = PRIMALS
        .iter()
        .map(|tag| (need.amount(tag) + 99) / 100)
        .chain(have.map(|v| v / 100))
        .collect();
}

pub fn taken(host: &mut dyn ServerHost, event: &MenuSlotTakeEvent<'_>) {
    let Some(pos) = event
        .pos
        .filter(|_| event.menu == BLOCK && event.slot == RESULT as i32)
    else {
        return;
    };
    if let Some(view) = VIEWS.lock().ok().as_mut().and_then(|v| v.get_mut(&pos)) {
        view.offered = None;
    }
    let level = host
        .player(event.player)
        .and_then(|player| player.entity().level(&*host));
    let Some(level) = level else {
        return;
    };
    let mut items = Game::at(&mut *host, level).item_slots(pos);
    if items.len() < SLOTS {
        return;
    }
    let Some(offer) = offer(host, &items, event.player) else {
        log::error!("{BLOCK}: a result was taken that nothing makes");
        return;
    };
    if offer.arcane
        && let Some(mut wand) = wand_in(&items)
    {
        let discount = wand::discount(host, event.player);
        if wand.pay(&hundredths(&offer.price), discount) {
            wand_store(&mut items, &wand);
        }
    }
    let mut game = Game::at(host, level).with_player(event.player, None);
    for (cell, slot) in GRID.enumerate() {
        items[slot] = items[slot].take().and_then(|stack| stack.shrink(1));
        if let Some(kept) = offer.kept.get(cell).cloned().flatten() {
            if items[slot].is_none() {
                items[slot] = game.engine(&kept);
            } else {
                game.give(&kept);
            }
        }
    }
    items[RESULT] = None;
    for (slot, stack) in items.into_iter().enumerate() {
        game.set_item_slot(pos, slot as u32, stack);
    }
}

pub fn closed(event: &PlayerContainerCloseEvent<'_>) {
    if event.menu != BLOCK {
        return;
    }
    if let Ok(mut views) = VIEWS.lock() {
        views.retain(|_, view| view.player != event.player);
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let viewed = VIEWS.lock().ok().and_then(|mut v| v.remove(&pos)).is_some();
    if !viewed {
        return;
    }
    if let Some(mut game) = Game::new(host)
        && game.native_block(pos) == BLOCK
    {
        game.set_item_slot(pos, RESULT as u32, None);
    }
}

pub fn wand_at(host: &mut dyn ServerHost, table: [i32; 3]) -> Option<Wand> {
    let game = Game::new(host)?;
    if game.native_block(table) != BLOCK {
        return None;
    }
    let items = game.item_slots(table);
    (items.len() >= SLOTS).then(|| wand_in(&items)).flatten()
}

pub fn store_wand(host: &mut dyn ServerHost, table: [i32; 3], wand: &Wand) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let mut items = game.item_slots(table);
    if items.len() < SLOTS {
        return;
    }
    wand_store(&mut items, wand);
    game.set_item_slot(table, WAND as u32, items[WAND].clone());
}

struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.may_place &= match event.slot {
            RESULT => false,
            WAND => is_wand(event.stack),
            _ => true,
        };
    }

    fn menu_slot_pickup(&self, _: &dyn Host, event: &mut MenuSlotPickupEvent<'_>) {
        if event.container != MenuContainer::Main || event.slot != RESULT {
            return;
        }
        let (Some(pos), Some(player)) = (event.context.pos, event.context.player) else {
            return;
        };
        let Ok(views) = VIEWS.lock() else {
            return;
        };
        let Some(view) = views.get(&pos) else {
            return;
        };
        event.may_pickup &= view.player == player
            && view.offered.as_ref().is_some_and(|offered| {
                (WAND..SLOTS)
                    .all(|i| event.context.slot(MenuContainer::Main, i) == offered[i].as_ref())
            });
    }
}

struct Worktable;

#[mod_api::horizon_part]
impl BlockEntityPart for Worktable {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(host, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        match event.slot as usize {
            RESULT => Some(false),
            WAND => Some(is_wand(event.stack)),
            _ => None,
        }
    }

    fn menu_quick_move_v2(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveV2Event<'_>,
    ) -> Flow {
        if event.slot < event.container_slots {
            return Flow::Continue;
        }
        let Some(held) = event.stack.as_ref() else {
            return Flow::Continue;
        };
        let to = if is_wand(held) { WAND..WAND + 1 } else { GRID };
        put(&*host, &mut event.entity.items, to, event.stack);
        Flow::Cancel
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen::screen())
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screen::draw(event);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Worktable {}

struct Click;

#[mod_api::horizon_part]
impl BlockPart for Click {
    fn use_item_on(
        &self,
        _: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if let Ok(mut views) = VIEWS.lock() {
            let view = View {
                player: event.click.player,
                offered: None,
            };
            views.insert(event.click.pos, view);
        }
        None
    }
}

struct Table;

#[mod_api::horizon_part]
impl BlockPart for Table {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let wand = stack::read::<Wand>(held, "wand")?;
        if wand.rod_data().is_some_and(|rod| rod.staff) {
            return None;
        }
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.native_block(pos) != TABLE {
            return None;
        }
        game.set_block(pos, BLOCK);
        game.set_item_slot(pos, WAND as u32, Some(held.clone()));
        game.set_held(&Stack {
            item: "minecraft:air".into(),
            count: 0,
            damage: 0,
            extra: None,
        });
        game.play_sound(
            "minecraft:ui.button.click",
            pos.map(|c| f64::from(c) + 0.5),
            0.15,
            0.5,
        );
        Some(InteractionResult::Success)
    }
}

fn put(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    to: Range<usize>,
    stack: &mut Option<ItemStack>,
) {
    let slots = items.get_mut(to).unwrap_or_default();
    for there in slots.iter_mut().flatten() {
        let Some(held) = stack.as_ref().filter(|held| held.is_stackable_with(there)) else {
            continue;
        };
        let most = host.max_stack_size(held.item()).unwrap_or(64);
        let count = held.count().min(most.saturating_sub(there.count()));
        if count > 0 && there.grow(count).is_ok() {
            *stack = stack.take().and_then(|held| held.shrink(count));
        }
    }
    if let Some(empty) = slots.iter_mut().find(|slot| slot.is_none()) {
        *empty = stack.take();
    }
}
