mod binder;
mod desk;
mod link;
pub(crate) mod receptacle_place;
pub mod title;

use crate::items::{page, writing_desk_item};
use ex::block_entities::page_binder::{self, AGE_BOOK, COVER, OUTPUT};
use ex::block_entities::writing_desk::{
    self, GLASS_BOTTLE, INK, INK_CAPACITY, LINK_BOOK, LIQUID, NOTEBOOK, PAGE, PAPER, TAB_SLOTS,
    VIAL,
};
use ex::blocks::writing_desk::other_half;
use mod_api::*;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_hooks::bridge;
use rekkit_hooks::machine;
use rekkit_hooks::{Entity, Game};
use std::sync::{Mutex, OnceLock};

const DESK_ID: &str = "mystcraft:writing_desk";
const BINDER_ID: &str = "mystcraft:bookbinder";
const LINK_ID: &str = "mystcraft:linkmodder";
pub const TITLE: &str = "mystcraft:title";
pub const PAGES: &str = "mystcraft_pages";
pub const TITLE_LIMIT: usize = 20;
pub const SCROLL_UP: i32 = 1;
pub const SCROLL_DOWN: i32 = 2;
pub const SYMBOL_UP: i32 = 5;
pub const SYMBOL_DOWN: i32 = 6;
pub const WRITE_BASE: i32 = 100;
pub const TAKE_BASE: i32 = 200;
pub const BUILD: i32 = 99;
pub const SCROLL_STEP: usize = 4;
pub const SYMBOL_STEP: usize = 8;
pub const DESK_WINDOW_X: f32 = 228.0;
const SIZE: [f32; 2] = [176.0, 166.0];
const DESK_SIZE: [f32; 2] = [404.0, 166.0];
const DESK_LEFT_SIZE: [f32; 2] = [228.0, 166.0];
const DESK_RIGHT: &str = "mystcraft:gui/writingdesk";
const DESK_RIGHT_PART: [f32; 4] = [0.0, 0.0, 176.0, 166.0];
const DESK_RIGHT_AT: [f32; 2] = [228.0, 0.0];
const REACH: f64 = 8.0;
const DESK_BUTTONS: [(i32, [f32; 2], [f32; 2]); 4] = [
    (SCROLL_UP, [8.0, 146.0], [16.0, 9.0]),
    (SCROLL_DOWN, [30.0, 146.0], [16.0, 9.0]),
    (SYMBOL_UP, [178.0, 124.0], [16.0, 9.0]),
    (SYMBOL_DOWN, [200.0, 124.0], [16.0, 9.0]),
];
pub(super) const BINDER_BUTTONS: [(i32, [f32; 2], [f32; 2]); 3] = [
    (BUILD, [152.0, 46.0], [22.0, 10.0]),
    (SCROLL_UP, [142.0, 48.0], [10.0, 9.0]),
    (SCROLL_DOWN, [142.0, 68.0], [10.0, 9.0]),
];
pub(super) const LINK_BASE: i32 = 2000;
pub(super) const LINK_BUTTONS: [(i32, [f32; 2], [f32; 2]); 5] = [
    (LINK_BASE, [104.0, 20.0], [66.0, 11.0]),
    (LINK_BASE + 1, [104.0, 33.0], [66.0, 11.0]),
    (LINK_BASE + 2, [104.0, 46.0], [66.0, 11.0]),
    (LINK_BASE + 3, [104.0, 59.0], [66.0, 11.0]),
    (LINK_BASE + 4, [104.0, 72.0], [66.0, 11.0]),
];
pub(super) const LIST_ORIGIN: [f32; 2] = [30.0, 48.0];
pub(super) const LIST_STEP: f32 = 9.0;
pub(super) const LIST_WIDTH: f32 = 110.0;
pub(super) const LIST_ROWS: usize = 4;

fn buttons(kind: Kind) -> &'static [(i32, [f32; 2], [f32; 2])] {
    match kind {
        Kind::Desk => &DESK_BUTTONS[..],
        Kind::Binder => &BINDER_BUTTONS[..],
        Kind::Link => &LINK_BUTTONS[..],
    }
}

pub(super) fn rect(at: [f32; 2], size: [f32; 2]) -> [f32; 4] {
    [at[0], at[1], size[0], size[1]]
}

fn inside(at: [f32; 2], from: [f32; 2], size: [f32; 2]) -> bool {
    (from[0]..from[0] + size[0]).contains(&at[0]) && (from[1]..from[1] + size[1]).contains(&at[1])
}

fn cell_at(kind: Kind, at: [f32; 2]) -> Option<usize> {
    match kind {
        Kind::Desk => (0..CELL_COUNT).find(|&i| {
            let from = [
                CELL_ORIGIN[0] + (i % CELL_COLS) as f32 * CELL_STEP,
                CELL_ORIGIN[1] + (i / CELL_COLS) as f32 * CELL_STEP,
            ];
            inside(at, from, [CELL_SIZE; 2])
        }),
        Kind::Binder => (0..LIST_ROWS).find(|&i| {
            inside(
                at,
                [LIST_ORIGIN[0], LIST_ORIGIN[1] + i as f32 * LIST_STEP],
                [LIST_WIDTH, LIST_STEP],
            )
        }),
        Kind::Link => None,
    }
}

fn cell_base(kind: Kind) -> i32 {
    match kind {
        Kind::Binder => TAKE_BASE,
        _ => WRITE_BASE,
    }
}

fn screen_kind(host: &dyn ClientHost) -> Option<Kind> {
    let id = host.screen_menu()?.kind(host)??;
    kind_of(&id)
}
pub const CELL_ORIGIN: [f32; 2] = [DESK_WINDOW_X + 60.0, 40.0];
pub const CELL_STEP: f32 = 20.0;
pub const CELL_SIZE: f32 = 16.0;
pub const CELL_COLS: usize = 4;
pub const CELL_COUNT: usize = 8;

static PENDING: Mutex<i32> = Mutex::new(0);
static VIEW: Mutex<i32> = Mutex::new(0);
static KEYS: OnceLock<Vec<(ItemKey, &'static str)>> = OnceLock::new();

const ITEM_IDS: [&str; 13] = [
    "mystcraft:page",
    NOTEBOOK,
    AGE_BOOK,
    LINK_BOOK,
    PAPER,
    VIAL,
    LIQUID,
    GLASS_BOTTLE,
    "minecraft:leather",
    writing_desk_item::ID,
    "mystcraft:bookbinder",
    "mystcraft:linkmodder",
    INK,
];

#[derive(Clone, Copy)]
pub enum Kind {
    Desk,
    Binder,
    Link,
}

const KINDS: [Kind; 3] = [Kind::Desk, Kind::Binder, Kind::Link];

impl Kind {
    fn id(self) -> &'static str {
        match self {
            Kind::Desk => DESK_ID,
            Kind::Binder => BINDER_ID,
            Kind::Link => LINK_ID,
        }
    }

    fn slots(self) -> usize {
        match self {
            Kind::Desk => TAB_SLOTS.end,
            Kind::Binder => COVER + 1,
            Kind::Link => 1,
        }
    }

    fn texture(self) -> &'static str {
        match self {
            Kind::Desk => "mystcraft:gui/writingdesk_left",
            Kind::Binder => "mystcraft:gui/pagebinder",
            Kind::Link => "mystcraft:gui/single_slot",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Kind::Desk => "Writing Desk",
            Kind::Binder => "Page Binder",
            Kind::Link => "Link Modifier",
        }
    }

    fn size(self) -> [f32; 2] {
        match self {
            Kind::Desk => DESK_SIZE,
            _ => SIZE,
        }
    }

    fn sheet(self) -> [f32; 2] {
        match self {
            Kind::Desk => DESK_LEFT_SIZE,
            _ => self.size(),
        }
    }

    fn slot_at(self) -> Vec<Option<[f32; 2]>> {
        match self {
            Kind::Desk => vec![
                Some([241.0, 60.0]),
                Some([241.0, 8.0]),
                Some([385.0, 8.0]),
                Some([385.0, 60.0]),
                Some([37.0, 14.0]),
                Some([37.0, 51.0]),
                Some([37.0, 88.0]),
                Some([37.0, 125.0]),
            ],
            Kind::Binder => vec![Some([8.0, 27.0]), Some([152.0, 27.0]), Some([8.0, 60.0])],
            Kind::Link => vec![Some([80.0, 35.0])],
        }
    }

    fn inventory_x(self) -> f32 {
        match self {
            Kind::Desk => 241.0,
            _ => 8.0,
        }
    }

    fn inventory_y(self) -> f32 {
        84.0
    }

    fn screen(self) -> Screen {
        let size = self.size();
        Screen {
            width: size[0],
            height: size[1],
            slots: self.slot_at(),
            inventory_x: self.inventory_x(),
            inventory_y: self.inventory_y(),
            own_labels: true,
            ..Screen::default()
        }
    }

    fn inputs(self) -> Vec<usize> {
        match self {
            Kind::Desk => (0..self.slots()).collect(),
            Kind::Binder => vec![page_binder::INPUT, COVER],
            Kind::Link => vec![0],
        }
    }

    fn outputs(self) -> Vec<usize> {
        match self {
            Kind::Desk => (0..self.slots()).collect(),
            Kind::Binder => vec![OUTPUT],
            Kind::Link => vec![0],
        }
    }

    fn admits(self, slot: usize, item: ItemKey) -> bool {
        let Some(id) = id_of(item) else {
            return false;
        };
        match self {
            Kind::Desk => writing_desk::accepts(slot, id),
            Kind::Binder => page_binder::accepts(slot, id),
            Kind::Link => slot == 0 && id == LINK_BOOK,
        }
    }
}

pub(super) fn id_of(item: ItemKey) -> Option<&'static str> {
    KEYS.get()?
        .iter()
        .find(|(key, _)| *key == item)
        .map(|(_, id)| *id)
}

pub(super) fn key_of(id: &str) -> Option<ItemKey> {
    KEYS.get()?
        .iter()
        .find(|(_, known)| *known == id)
        .map(|(key, _)| *key)
}

pub(super) fn stack_of(id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(key_of(id)?, count)
}

pub(super) fn resized(stack: &ItemStack, count: u32) -> Option<ItemStack> {
    let mut out = ItemStack::new(stack.item(), count)?;
    bridge::set_custom_data(&mut out, &bridge::custom_data(stack), None);
    Some(out)
}

pub(super) fn symbol_of(stack: &ItemStack) -> Option<String> {
    bridge::custom_data(stack)
        .remove(page::KEY)
        .filter(|id| !id.is_empty())
}

pub(super) fn page_with(symbol: &str) -> Option<ItemStack> {
    let mut stack = stack_of(PAGE, 1)?;
    let data = std::collections::HashMap::from([(page::KEY.to_owned(), symbol.to_owned())]);
    bridge::set_custom_data(&mut stack, &data, None);
    Some(stack)
}

pub(super) fn set_pages(stack: &mut ItemStack, pages: &[String]) -> Option<()> {
    let json = ::serde_json::to_string(pages).ok()?;
    let mut data = bridge::custom_data(stack);
    data.insert(PAGES.to_owned(), json);
    bridge::set_custom_data(stack, &data, None);
    Some(())
}

pub(super) fn ink_of(nbt: &Compound) -> u32 {
    machine::tank(nbt, 0, INK_CAPACITY).amount_mb()
}

pub(super) fn set_ink(nbt: &mut Compound, amount: u32) {
    let mut tank = FluidTank::new(INK_CAPACITY);
    tank.contents = (amount > 0).then(|| FluidStack::new(INK, amount));
    machine::set_tanks(nbt, &[&tank]);
}

pub(super) fn symbol_id(index: i32) -> Option<&'static str> {
    let at = usize::try_from(index - 1).ok()?;
    ex::symbols::all().nth(at).map(|symbol| symbol.id)
}

pub(super) fn symbol_index(id: &str) -> i32 {
    ex::symbols::all()
        .position(|symbol| symbol.id == id)
        .map_or(0, |at| at as i32 + 1)
}

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(ITEM_IDS.iter().map(|id| (r.item_key(id), *id)).collect());
    title::register(r);
    receptacle_place::register(r);
    for kind in KINDS {
        let name = kind.id().trim_start_matches("mystcraft:");
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        let _ = r.block_entity_part(&entity, Part(kind));
        let block = r.block_key(kind.id());
        r.block_container(
            &block,
            ModContainer {
                slots: kind.slots(),
                menu: Some(kind.id().into()),
                inputs: kind.inputs(),
                outputs: kind.outputs(),
                faces: std::array::from_fn(|_| kind.inputs()),
            },
        );
        r.menu_part(kind.id(), SlotRules(kind));
    }
}

fn kind_of(id: &str) -> Option<Kind> {
    KINDS.into_iter().find(|kind| kind.id() == id)
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let Some(kind) = kind_of(&game.native_block(pos)) else {
        return;
    };
    if !matches!(kind, Kind::Desk) {
        drain(&mut game, pos);
    }
    match kind {
        Kind::Desk => {
            let other = other_of(&game, pos);
            if game.native_block(other) == DESK_ID {
                drain(&mut game, other);
                game.set_block(other, "minecraft:air");
            }
        }
        Kind::Binder => {
            let pages = game
                .native_with_mod_block_entity(pos, |other| {
                    machine::get::<Vec<String>>(&other.nbt, PAGES)
                })
                .flatten()
                .unwrap_or_default();
            for symbol in pages {
                if let Some(stack) = page_with(&symbol) {
                    let stack = game.stack(&stack);
                    game.pop_resource(pos, stack);
                }
            }
            game.native_with_mod_block_entity(pos, |other| {
                machine::put(&mut other.nbt, PAGES, &Vec::<String>::new())
            });
        }
        Kind::Link => {}
    }
}

fn other_of(game: &Game, pos: [i32; 3]) -> [i32; 3] {
    let facing = game
        .native_block_property(pos, "facing")
        .unwrap_or_default();
    let step = writing_desk_item::step(&facing);
    let sign = if game.native_block_property(pos, "part").as_deref() == Some("head") {
        -1
    } else {
        1
    };
    other_half(pos, [step[0] * sign, 0, step[2] * sign])
}

fn orphaned(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) -> bool {
    let pos = event.pos;
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    if game.native_block(pos) != DESK_ID {
        return false;
    }
    let other = other_of(&game, pos);
    if matches!(
        game.native_block(other).as_str(),
        DESK_ID | "minecraft:void_air"
    ) {
        return false;
    }
    for slot in event.entity.items.iter_mut() {
        if let Some(item) = slot.take() {
            let stack = game.stack(&item);
            game.pop_resource(pos, stack);
        }
    }
    game.set_block(pos, "minecraft:air");
    true
}

fn is_head(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block(pos) == DESK_ID
        && game.native_block_property(pos, "part").as_deref() == Some("head")
}

fn forward_from_head(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) -> bool {
    let pos = event.pos;
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    if !is_head(&game, pos) {
        return false;
    }
    let foot = other_of(&game, pos);
    if game.native_block(foot) != DESK_ID || is_head(&game, foot) {
        return true;
    }
    for (index, slot) in event.entity.items.iter_mut().enumerate() {
        let Some(item) = slot.clone() else {
            continue;
        };
        if game.item_slot(foot, index as u32).is_none()
            && game.set_item_slot(foot, index as u32, Some(item))
        {
            *slot = None;
        }
    }
    true
}

fn drain(game: &mut Game, at: [i32; 3]) {
    for (index, slot) in game.item_slots(at).into_iter().enumerate() {
        let Some(item) = slot else {
            continue;
        };
        let stack = game.stack(&item);
        game.set_item_slot(at, index as u32, None);
        game.pop_resource(at, stack);
    }
}

pub fn set_title(host: &mut dyn ServerHost, pos: [i32; 3], title: &str) -> bool {
    if title.chars().count() > TITLE_LIMIT {
        return false;
    }
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    game.native_with_mod_block_entity(pos, |other| {
        machine::put(&mut other.nbt, TITLE, &title.to_owned())
    })
    .is_some()
}

fn refresh(kind: Kind, entity: &mut Entity) {
    entity.data = match kind {
        Kind::Desk => desk::data(entity),
        Kind::Binder => binder::data(entity),
        Kind::Link => link::data(entity),
    };
}

fn tick(kind: Kind, event: &mut BlockEntityTickEvent<'_>) {
    let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
    match kind {
        Kind::Desk => desk::tick(&mut entity),
        Kind::Binder => binder::tick(&mut entity),
        Kind::Link => {}
    }
    refresh(kind, &mut entity);
    if *entity != *event.entity {
        *event.entity = (*entity).clone();
    }
}

fn draw(kind: Kind, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    let values: Vec<i64> = event.data.iter().map(|value| i64::from(*value)).collect();
    let size = kind.size();
    {
        let mut page =
            rekkit_hooks::page::Page::new(event.draw, event.origin, kind.texture(), kind.sheet());
        if matches!(kind, Kind::Desk) {
            page.sprite(DESK_RIGHT, DESK_RIGHT_PART, DESK_RIGHT_AT, None);
        }
        page.title(kind.title(), size[0], 6.0);
        match kind {
            Kind::Desk => desk::draw(&mut page, &values),
            Kind::Binder => binder::draw(&mut page, &values),
            Kind::Link => link::draw(&mut page, &values),
        }
    }
    if matches!(kind, Kind::Desk) {
        desk::draw_cells(event.draw, &values);
    }
    title::draw(host, event);
}

pub fn press(host: &dyn ClientHost, at: [f32; 2], button: i32) -> bool {
    if title::press(host, at, button) {
        return true;
    }
    if button != 0 {
        return false;
    }
    let Some(kind) = screen_kind(host) else {
        return false;
    };
    let hit = buttons(kind)
        .iter()
        .find(|(_, from, size)| inside(at, *from, *size))
        .map(|(id, _, _)| *id);
    let send = match (hit, cell_at(kind, at)) {
        (Some(id), _) => id,
        (None, Some(i)) => {
            let view = VIEW.lock().map(|v| *v).unwrap_or(0);
            let index = view + i as i32;
            if index < 0 {
                return false;
            }
            cell_base(kind) + index
        }
        (None, None) => return false,
    };
    host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
    if let Ok(mut pending) = PENDING.lock() {
        *pending = send;
    }
    true
}

pub fn client_tick(host: &mut dyn ClientHost) {
    title::flush(host);
    let pressed = PENDING
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or(0);
    if pressed == 0 {
        return;
    }
    if let Some(menu) = host.screen_menu() {
        menu.click_button(host, pressed);
    }
}

pub(super) fn set_view(view: i32) {
    if let Ok(mut current) = VIEW.lock() {
        *current = view;
    }
}

struct SlotRules(Kind);

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main || event.slot >= self.0.slots() {
            return;
        }
        event.may_place &= self.0.admits(event.slot, event.stack.item());
    }
}

struct Part(Kind);

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if !matches!(self.0, Kind::Desk) {
            return None;
        }
        let click = event.click;
        let mut game = Game::new(host)?;
        if !is_head(&game, click.pos) {
            return None;
        }
        let foot = other_of(&game, click.pos);
        let player = game.host.player(click.player)?;
        game.open_menu(foot, player);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Part {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        rekkit_hooks::machine::sized(&mut event.entity.items, self.0.slots());
        if matches!(self.0, Kind::Desk) && (orphaned(host, event) || forward_from_head(host, event))
        {
            return;
        }
        tick(self.0, event);
    }

    fn pre_remove_side_effects(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if !matches!(self.0, Kind::Desk) {
            return;
        }
        let view = event.entity.data_view();
        let items: Vec<ItemStack> = (0..view.item_slots())
            .filter_map(|slot| view.item_slot(slot).cloned())
            .collect();
        event.drops.extend(items);
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(self.0.admits(event.slot as usize, event.stack.item()))
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(self.0.screen())
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        draw(self.0, host, event);
    }

    fn menu_button(&self, _: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let button = event.context.id;
        let mut entity = Entity::new(String::new(), (*event.entity).clone());
        match self.0 {
            Kind::Desk => desk::menu(&mut entity, button),
            Kind::Binder => binder::menu(&mut entity, button),
            Kind::Link => {
                let _ = link::menu(&mut entity, button);
            }
        }
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }
}
