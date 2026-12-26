//! Railcraft's cart detectors on the world: the carts near each detector, read into what `rail::detector` tests,
//! and the redstone it gives.

use super::loaders::{icon, liquid_filter, phantom_cart};
use super::owner;
use super::{carts, id, screens};
use mod_api::*;
use rail::detector::{
    self, Animal, Animals, CartSeen, Count, Detector, Filter, ItemMode, ItemStack, Items, Rider,
    RiderKind, Tank, TankState, Villagers,
};
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Game, Stack, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// The detector blocks, by the name after `detector_`.
const KINDS: [(&str, Detector); 16] = [
    ("any", Detector::Any),
    ("empty", Detector::Empty),
    ("mob", Detector::Mob),
    ("powered", Detector::Powered),
    ("player", Detector::Player),
    ("explosive", Detector::Explosive),
    ("energy", Detector::Energy),
    ("age", Detector::Age),
    ("advanced", Detector::Advanced),
    ("train", Detector::Train),
    ("locomotive", Detector::Locomotive),
    ("tank", Detector::Tank),
    ("item", Detector::Item),
    ("animal", Detector::Animal),
    ("sheep", Detector::Sheep),
    ("villager", Detector::Villager),
];

/// Reach past the block on every side (`TileDetector#getCarts`, `SENSITIVITY`).
const REACH: f64 = 0.2;
/// The most carts of one train that are counted.
const MOST_TRAIN: usize = 64;

/// What a detector keeps: the ticks left before its next test.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    wait: u32,
    /// The detector's saved settings (its screen's); None keeps the original's defaults.
    settings: Option<Filter>,
    /// The villager detector's profession (the mode keeps it only while it is Equals or Not).
    profession: u8,
}

struct Part;

struct Device;

fn kind_of(name: &str) -> Option<Detector> {
    let short = name.strip_prefix("railcraft:detector_")?;
    KINDS
        .iter()
        .find(|(n, _)| *n == short)
        .map(|(_, kind)| *kind)
}

/// The filter a detector starts with, as the original's defaults (the screens that set them come later).
fn default_filter(kind: Detector) -> Filter {
    match kind {
        Detector::Advanced => Filter::Advanced(vec![None; 9]),
        Detector::Train => Filter::Train(5),
        Detector::Locomotive => Filter::Locomotive([None, None]),
        Detector::Tank => Filter::Tank {
            liquid: None,
            state: TankState::Void,
        },
        Detector::Item => Filter::Item {
            mode: ItemMode::Anything,
            count: Count::AtLeast,
            slots: vec![None; 9],
        },
        Detector::Animal => Filter::Animal(Animals::default()),
        Detector::Sheep => Filter::Sheep(None),
        Detector::Villager => Filter::Villager(Villagers::Any),
        _ => Filter::None,
    }
}

/// The carts in a train, counted from the cart's links, itself included.
fn train_size(host: &mut dyn ServerHost, start: EntityRef) -> u32 {
    let mut seen = HashSet::new();
    let mut todo = vec![start];
    while let Some(cart) = todo.pop() {
        let Some(uuid) = cart.uuid(host) else {
            continue;
        };
        if seen.len() >= MOST_TRAIN || !seen.insert(uuid) {
            continue;
        }
        for other in carts::data(host, cart).links.0.into_iter().flatten() {
            if let Some(entity) = host.entity_by_uuid(EntityUuid(other)) {
                todo.push(entity);
            }
        }
    }
    seen.len().max(1) as u32
}

fn animal_of(id: &str) -> Animal {
    match id {
        "minecraft:chicken" => Animal::Chicken,
        "minecraft:cow" => Animal::Cow,
        "minecraft:pig" => Animal::Pig,
        "minecraft:mooshroom" => Animal::Mooshroom,
        "minecraft:wolf" => Animal::Wolf,
        _ => Animal::Other,
    }
}

/// The original's number for a villager's profession; one it did not have counts as a farmer.
fn profession(data: Option<&Tag>) -> u8 {
    let Some(Tag::Compound(data)) = data else {
        return 0;
    };
    let Some(Tag::String(name)) = data.get(&"profession".into()) else {
        return 0;
    };
    match name
        .to_string()
        .unwrap_or_default()
        .trim_start_matches("minecraft:")
    {
        "librarian" => 1,
        "cleric" => 2,
        "armorer" | "toolsmith" | "weaponsmith" => 3,
        "butcher" => 4,
        _ => 0,
    }
}

/// A rider, by its entity type and its saved data.
fn rider_of(game: &mut Game, rider: EntityRef) -> Rider {
    let type_id = rider
        .kind(&*game.host)
        .map(|kind| kind.id(&*game.host).to_string())
        .unwrap_or_default();
    let data = if type_id == "minecraft:player" {
        Compound::default()
    } else {
        rider.nbt(&mut *game.host).unwrap_or_default()
    };
    let age = data.get(&"Age".into());
    let kind = match type_id.as_str() {
        "minecraft:player" => RiderKind::Player,
        "minecraft:sheep" => RiderKind::Sheep {
            wool: match data.get(&"Color".into()) {
                Some(Tag::Byte(colour)) => colour.unsigned_abs(),
                _ => 0,
            },
            sheared: matches!(data.get(&"Sheared".into()), Some(Tag::Byte(1))),
        },
        "minecraft:villager" => RiderKind::Villager(profession(data.get(&"VillagerData".into()))),
        other if game.host.entity_type_is_animal(other) => RiderKind::Animal(animal_of(other)),
        other if game.host.entity_type_is_enemy(other) => RiderKind::Hostile,
        _ => RiderKind::Other,
    };
    Rider {
        kind,
        ageable: age.is_some(),
        baby: matches!(age, Some(Tag::Int(..0))),
    }
}

/// A chest or hopper cart's slots, through the entity's item capability.
fn items_of(game: &mut Game, entity: EntityRef) -> Option<Items> {
    let handler = entity.capability(&mut *game.host, &ENTITY_ITEMS, ())?;
    let slots = handler.size(&mut *game.host);
    let mut stacks = Vec::new();
    let mut used = 0;
    for index in 0..slots {
        let Some(resource) = handler.resource(&mut *game.host, index) else {
            continue;
        };
        used += 1;
        let item = game.item_id(resource.item());
        let amount = handler.amount(&mut *game.host, index);
        stacks.push((item, amount));
    }
    Some(Items {
        stacks,
        used,
        slots: slots as u32,
    })
}

/// What the engine tells of a minecart. The fluid of a tank cart, the energy of an energy cart and a locomotive's
/// colours are not read yet: they are left empty.
fn read_cart(game: &mut Game, entity: EntityRef) -> Option<CartSeen> {
    let cart = game.host.minecart(entity)?;
    let kind = cart.kind(&*game.host);
    let cart_item = kind.and_then(|kind| {
        Some(match kind {
            MinecartKind::Rideable => "minecraft:minecart",
            MinecartKind::Chest => "minecraft:chest_minecart",
            MinecartKind::Furnace => "minecraft:furnace_minecart",
            MinecartKind::Tnt => "minecraft:tnt_minecart",
            MinecartKind::Hopper => "minecraft:hopper_minecart",
            MinecartKind::CommandBlock => "minecraft:command_block_minecart",
            _ => return None,
        })
    });
    let items = match kind {
        Some(MinecartKind::Chest | MinecartKind::Hopper) => items_of(game, entity),
        _ => None,
    };
    let riders = entity
        .passengers(&*game.host)
        .unwrap_or_default()
        .into_iter()
        .map(|rider| rider_of(game, rider))
        .collect();
    let train = train_size(&mut *game.host, entity);
    let tank = super::cart_kinds::tank(&mut *game.host, entity).map(|tank| Tank {
        liquid: tank.liquid,
        amount: tank.amount as u32,
        capacity: tank.capacity as u32,
    });
    let locomotive = super::locomotive::colours(&mut *game.host, entity).map(|(a, b)| [a, b]);
    let energy = super::cart_kinds::energy(&mut *game.host, entity).is_some();
    Some(CartSeen {
        tank,
        locomotive,
        energy,
        cart_item: super::cart_kinds::kind(game.host, entity)
            .or(cart_item)
            .map(str::to_owned),
        rideable: kind == Some(MinecartKind::Rideable),
        riders,
        items,
        powered: cart.fuel(&*game.host).is_some_and(|fuel| fuel > 0),
        explosive: kind == Some(MinecartKind::Tnt),
        name: entity.name(&*game.host),
        train,
    })
}

/// The carts within reach of a detector, on every side.
fn carts_near(game: &mut Game, pos: [i32; 3]) -> Vec<CartSeen> {
    // `CartTools.getMinecartsOnAllSides`: each neighbouring cell, shrunk by REACH on every side.
    const SIDES: [[i32; 3]; 6] = [
        [0, -1, 0],
        [0, 1, 0],
        [0, 0, -1],
        [0, 0, 1],
        [-1, 0, 0],
        [1, 0, 0],
    ];
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    for side in SIDES {
        let at = [pos[0] + side[0], pos[1] + side[1], pos[2] + side[2]];
        let min = at.map(|v| f64::from(v) + REACH);
        let max = at.map(|v| f64::from(v) + 1.0 - REACH);
        let Some(entities) = game.level.entities_in(&*game.host, min, max) else {
            continue;
        };
        for entity in entities {
            let Some(uuid) = entity.uuid(&mut *game.host) else {
                continue;
            };
            if game.host.minecart(entity).is_some()
                && seen.insert(uuid)
                && let Some(cart) = read_cart(game, entity)
            {
                found.push(cart);
            }
        }
    }
    found
}

pub fn register(r: &mut dyn Registrar) {
    let mut names = Vec::new();
    for (name, _) in KINDS {
        let block = format!("detector_{name}");
        let key = r.block_key(&id(&block));
        r.block_part(key, Part);
        names.push(block);
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let kind = r.block_entity_type("detector").blocks(&names).build();
    if let Err(error) = r.block_entity_part(&kind, Device) {
        log::error!("railcraft:detector: {error:?}");
    }
    for block in [
        "detector_item",
        "detector_advanced",
        "detector_tank",
        "detector_animal",
        "detector_sheep",
        "detector_villager",
        "detector_train",
        "detector_locomotive",
    ] {
        if let Some(sheet) = screens::sheet(block) {
            screens::container(r, block, sheet, [&[], &[], &[]]);
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Part {
    /// A detector's front is up, its notified side by default (`TileDetector`'s direction).
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let facing = super::ovens::facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_property(event.state, "powered") == Some("true") {
            event.signal = i32::from(rail::signal::POWER);
        }
    }

    /// Opens the item detector's screen (`EnumGui.DETECTOR_ITEM`); the other kinds have none yet.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?;
        let pos = event.click.pos;
        if !has_screen(kind_of(&game.native_block(pos))?) {
            return None;
        }
        let player = game.host.player(event.click.player)?;
        game.open_menu(pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Device {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
        owner::face_vertical(host, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Device {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut kept = machine::load::<Kept>(&event.entity.nbt).unwrap_or_default();
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let Some(kind) = kind_of(&game.native_block(pos)) else {
            return;
        };
        // A train detector tests every 4 ticks; the others every tick.
        if detector::interval(kind) > 0 {
            if kept.wait > 0 {
                kept.wait -= 1;
                machine::store(&mut event.entity.nbt, &kept);
                return;
            }
            kept.wait = detector::interval(kind) - 1;
            machine::store(&mut event.entity.nbt, &kept);
        }
        let carts = carts_near(&mut game, pos);
        let filter = kept
            .settings
            .clone()
            .unwrap_or_else(|| default_filter(kind));
        let on = detector::strength(kind, &carts, &filter) > 0;
        let was = game.native_block_property(pos, "powered").as_deref() == Some("true");
        if on != was {
            game.native_set_block_property(pos, "powered", if on { "true" } else { "false" });
            game.native_update_signal_neighbors(pos);
        }
    }

    fn screen(&self, _: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(sheet_of(event.block)?))
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let Some(sheet) = sheet_of(event.block) else {
            return;
        };
        let block = short(event.block);
        screens::draw(sheet, event);
        let saved = shown(host, event.pos).unwrap_or_default().settings;
        match block {
            "detector_item" => draw_item(host, event, sheet, saved),
            "detector_advanced" => draw_advanced(host, event, sheet, saved),
            "detector_tank" => draw_tank(event, sheet, saved),
            "detector_animal" => draw_animal(event, sheet, saved),
            "detector_sheep" => draw_sheep(host, event, sheet, saved),
            "detector_villager" => draw_villager(event, sheet, saved),
            "detector_train" => draw_train(event, sheet, saved),
            "detector_locomotive" => draw_locomotive(host, event, sheet, saved),
            _ => {}
        }
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let at = event.at;
        let (_, id) = places(short(event.block))
            .into_iter()
            .find(|(rect, _)| inside(*rect, at))?;
        Some(if id >= 100 {
            id + i32::from(event.right)
        } else {
            id
        })
    }

    /// A button cycles a setting; a filter takes the held stack. The server keeps the saved settings.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.context.pos;
        let kind = kind_of(&game.native_block(pos));
        let held = event.carried.as_ref().map(|stack| game.stack(stack));
        let mut kept = machine::load::<Kept>(&event.entity.nbt).unwrap_or_default();
        let id = event.context.id;
        match kind {
            Some(Detector::Item) => item_press(&mut kept, id, held.as_ref()),
            Some(Detector::Advanced) => advanced_press(&mut kept, id, held.as_ref()),
            Some(Detector::Tank) => tank_press(&mut kept, id, held.as_ref()),
            Some(Detector::Animal) => animal_press(&mut kept, id),
            Some(Detector::Sheep) => sheep_press(&mut kept, id, held.as_ref()),
            Some(Detector::Villager) => villager_press(&mut kept, id),
            Some(Detector::Train) => train_press(&mut kept, id),
            Some(Detector::Locomotive) => locomotive_press(&mut kept, id, held.as_ref()),
            _ => return,
        }
        machine::store(&mut event.entity.nbt, &kept);
        game.sync(pos);
    }
}

/// The block name without its namespace.
fn short(block: &str) -> &str {
    block.strip_prefix("railcraft:").unwrap_or(block)
}

/// The screen's sheet for a detector block, if it has one.
fn sheet_of(block: &str) -> Option<&'static screens::Sheet> {
    screens::sheet(short(block))
}

/// Whether a detector kind has a screen (and a container that opens it).
fn has_screen(kind: Detector) -> bool {
    matches!(
        kind,
        Detector::Item
            | Detector::Advanced
            | Detector::Tank
            | Detector::Animal
            | Detector::Sheep
            | Detector::Villager
            | Detector::Train
            | Detector::Locomotive
    )
}

/// The saved settings the screen shows, from the block entity.
fn shown(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<Kept> {
    let level = host.client_session().client_level()?;
    let nbt = host.block_entity(level, pos?)?.data(host)?;
    Some(machine::load::<Kept>(&nbt).unwrap_or_default())
}

/// The buttons (ids 0-3) and filters (ids 100/200/300 + 2 slot, right click +1) of a detector screen, with their rectangles.
fn places(block: &str) -> Vec<([f32; 4], i32)> {
    match block {
        "detector_item" => {
            let mut list = vec![
                ([10.0, 20.0, 20.0, 12.0], 0),
                ([146.0, 20.0, 20.0, 12.0], 1),
                ([10.0, 40.0, 20.0, 12.0], 2),
                ([146.0, 40.0, 20.0, 12.0], 3),
            ];
            list.extend(
                (0..9i32).map(|i| ([8.0 + 18.0 * i as f32, 61.0, 16.0, 16.0], 100 + 2 * i)),
            );
            list
        }
        "detector_advanced" => (0..9i32)
            .map(|i| ([8.0 + 18.0 * i as f32, 24.0, 16.0, 16.0], 200 + 2 * i))
            .collect(),
        "detector_tank" => vec![
            ([95.0, 22.0, 60.0, 20.0], 0),
            ([26.0, 24.0, 16.0, 16.0], 300),
        ],
        "detector_animal" => ANIMAL_TOGGLES
            .iter()
            .enumerate()
            .map(|(i, (rect, _))| (*rect, i as i32))
            .collect(),
        "detector_sheep" => vec![([60.0, 24.0, 16.0, 16.0], 400)],
        "detector_villager" => vec![
            ([10.0, 25.0, 30.0, 20.0], 0),
            ([135.0, 25.0, 30.0, 20.0], 1),
            ([10.0, 55.0, 45.0, 15.0], 2),
            ([10.0, 75.0, 45.0, 15.0], 3),
            ([122.0, 55.0, 45.0, 15.0], 4),
            ([122.0, 75.0, 45.0, 15.0], 5),
        ],
        "detector_train" => vec![
            ([13.0, 50.0, 30.0, 20.0], 0),
            ([53.0, 50.0, 30.0, 20.0], 1),
            ([93.0, 50.0, 30.0, 20.0], 2),
            ([133.0, 50.0, 30.0, 20.0], 3),
        ],
        "detector_locomotive" => vec![
            ([35.0, 26.0, 16.0, 16.0], 400),
            ([35.0, 52.0, 16.0, 16.0], 402),
        ],
        _ => Vec::new(),
    }
}

fn inside([x, y, w, h]: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}

/// The item detector's mode, count and filter stacks: the saved ones, or the original's defaults.
fn item_settings(saved: Option<Filter>) -> (ItemMode, Count, Vec<Option<ItemStack>>) {
    match saved.unwrap_or_else(|| default_filter(Detector::Item)) {
        Filter::Item { mode, count, slots } => (mode, count, slots),
        _ => (ItemMode::Anything, Count::AtLeast, vec![None; 9]),
    }
}

/// The advanced detector's nine cart filters.
fn advanced_filters(saved: Option<Filter>) -> Vec<Option<String>> {
    match saved {
        Some(Filter::Advanced(filters)) => filters,
        _ => vec![None; 9],
    }
}

/// The tank detector's liquid and level.
fn tank_parts(saved: Option<Filter>) -> (Option<String>, TankState) {
    match saved {
        Some(Filter::Tank { liquid, state }) => (liquid, state),
        _ => (None, TankState::Void),
    }
}

const MODES: [ItemMode; 5] = [
    ItemMode::Empty,
    ItemMode::Full,
    ItemMode::Anything,
    ItemMode::Filtered,
    ItemMode::NotEmpty,
];
const COUNTS: [Count; 3] = [Count::AtLeast, Count::AtMost, Count::Exactly];
const TANK_STATES: [TankState; 11] = [
    TankState::Void,
    TankState::Empty,
    TankState::NotEmpty,
    TankState::Full,
    TankState::Quarter,
    TankState::Half,
    TankState::Most,
    TankState::LessThanQuarter,
    TankState::LessThanHalf,
    TankState::LessThanMost,
    TankState::LessThanFull,
];
/// The most a filter stack holds (`PhantomInventory`'s stack limit).
const FILTER_MAX: u32 = 127;

fn mode_name(mode: ItemMode) -> &'static str {
    match mode {
        ItemMode::Empty => "Empty",
        ItemMode::Full => "Full",
        ItemMode::Anything => "Anything",
        ItemMode::Filtered => "Filtered",
        ItemMode::NotEmpty => "Not Empty",
    }
}

fn count_name(count: Count) -> &'static str {
    match count {
        Count::AtLeast => "At Least",
        Count::AtMost => "At Most",
        Count::Exactly => "Exactly",
    }
}

/// The button's label for a tank level (`TileDetectorTank.ButtonState`).
fn tank_label(state: TankState) -> &'static str {
    match state {
        TankState::Void => "L = ?",
        TankState::Empty => "L = 0%",
        TankState::NotEmpty => "L > 0%",
        TankState::Full => "L = 100%",
        TankState::Quarter => "L >= 25%",
        TankState::Half => "L >= 50%",
        TankState::Most => "L >= 75%",
        TankState::LessThanQuarter => "L < 25%",
        TankState::LessThanHalf => "L < 50%",
        TankState::LessThanMost => "L < 75%",
        TankState::LessThanFull => "L < 100%",
    }
}

/// The next (or, `step` around, the previous) entry of `order`.
fn cycle<T: Copy + PartialEq>(order: &[T], at: T, step: usize) -> T {
    let i = order.iter().position(|&t| t == at).unwrap_or(0);
    order[(i + step) % order.len()]
}

/// The filter slot a phantom id names.
fn slot_of(id: i32) -> usize {
    ((id % 100) / 2) as usize
}

fn item_press(kept: &mut Kept, id: i32, held: Option<&Stack>) {
    let (mut mode, mut count, mut slots) = item_settings(kept.settings.take());
    match id {
        0 => mode = cycle(&MODES, mode, 4),
        1 => mode = cycle(&MODES, mode, 1),
        2 => count = cycle(&COUNTS, count, 2),
        3 => count = cycle(&COUNTS, count, 1),
        _ => {
            if id / 100 == 1
                && mode == ItemMode::Filtered
                && let Some(cell) = slots.get_mut(slot_of(id))
            {
                phantom(cell, held, id % 2 == 1);
            }
        }
    }
    kept.settings = Some(Filter::Item { mode, count, slots });
}

fn advanced_press(kept: &mut Kept, id: i32, held: Option<&Stack>) {
    let mut filters = advanced_filters(kept.settings.take());
    if id / 100 == 2
        && let Some(cell) = filters.get_mut(slot_of(id))
    {
        phantom_cart(cell, held, id % 2 == 1);
    }
    kept.settings = Some(Filter::Advanced(filters));
}

fn tank_press(kept: &mut Kept, id: i32, held: Option<&Stack>) {
    let (mut liquid, mut state) = tank_parts(kept.settings.take());
    if id == 0 {
        state = cycle(&TANK_STATES, state, 1);
    } else if id / 100 == 3 {
        liquid_filter(&mut liquid, held, id % 2 == 1);
    }
    kept.settings = Some(Filter::Tank { liquid, state });
}

/// The phantom rules of `PhantomInventory`: a stack that is not the filter's item fills it (left: its
/// count, right: one); otherwise the count moves (left down, right up), and 0 clears it.
fn phantom(cell: &mut Option<ItemStack>, held: Option<&Stack>, right: bool) {
    let same = matches!((held, cell.as_ref()), (Some(h), Some(f)) if f.item == h.item);
    match held {
        Some(h) if !same => {
            *cell = Some(ItemStack {
                item: h.item.clone(),
                count: if right { 1 } else { h.count.min(FILTER_MAX) },
            });
        }
        _ => {
            if let Some(f) = cell.as_mut() {
                f.count = if right {
                    (f.count + 1).min(FILTER_MAX)
                } else {
                    f.count.saturating_sub(1)
                };
                if f.count == 0 {
                    *cell = None;
                }
            }
        }
    }
}

fn draw_item(
    host: &dyn ClientHost,
    event: &mut ScreenDrawV2Event<'_>,
    sheet: &screens::Sheet,
    saved: Option<Filter>,
) {
    let (mode, count, slots) = item_settings(saved);
    let filtered = mode == ItemMode::Filtered;
    if filtered {
        for (i, slot) in slots.iter().enumerate() {
            if let Some(stack) = slot {
                icon(
                    host,
                    event.draw,
                    event.origin,
                    &stack.item,
                    [8.0 + 18.0 * i as f32, 61.0],
                );
            }
        }
    }
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    page.title(mode_name(mode), sheet.size[0], 25.0);
    page.button([10.0, 20.0, 20.0, 12.0], "<");
    page.button([146.0, 20.0, 20.0, 12.0], ">");
    if filtered {
        page.button([10.0, 40.0, 20.0, 12.0], "<");
        page.button([146.0, 40.0, 20.0, 12.0], ">");
        page.title(count_name(count), sheet.size[0], 45.0);
        for (i, slot) in slots.iter().enumerate() {
            if let Some(stack) = slot
                && stack.count > 1
            {
                page.text(
                    &stack.count.to_string(),
                    [8.0 + 18.0 * i as f32, 70.0],
                    LABEL,
                );
            }
        }
    }
}

fn draw_advanced(
    host: &dyn ClientHost,
    event: &mut ScreenDrawV2Event<'_>,
    _sheet: &screens::Sheet,
    saved: Option<Filter>,
) {
    for (i, cart) in advanced_filters(saved).iter().enumerate() {
        if let Some(item) = cart {
            icon(
                host,
                event.draw,
                event.origin,
                item,
                [8.0 + 18.0 * i as f32, 24.0],
            );
        }
    }
}

fn draw_tank(event: &mut ScreenDrawV2Event<'_>, sheet: &screens::Sheet, saved: Option<Filter>) {
    let (_, state) = tank_parts(saved);
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    page.text("Filter", [50.0, 29.0], LABEL);
    page.button([95.0, 22.0, 60.0, 20.0], tank_label(state));
}

/// The animal toggles in the original's button ids order, with their rectangles (GuiDetectorAnimal's rows).
const ANIMAL_TOGGLES: [([f32; 4], &str); 7] = [
    ([11.0, 25.0, 50.0, 20.0], "Chicken"),
    ([72.0, 25.0, 50.0, 20.0], "Cow"),
    ([133.0, 25.0, 50.0, 20.0], "Pig"),
    ([194.0, 25.0, 50.0, 20.0], "Sheep"),
    ([21.0, 55.0, 50.0, 20.0], "Wolf"),
    ([92.0, 55.0, 70.0, 20.0], "Mooshroom"),
    ([183.0, 55.0, 50.0, 20.0], "Other"),
];
/// Wool colours by damage, and dye colours by the Java `EnumColor` order.
const WOOL: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];
const DYE: [&str; 16] = [
    "black",
    "red",
    "green",
    "brown",
    "blue",
    "purple",
    "cyan",
    "light_gray",
    "gray",
    "pink",
    "lime",
    "yellow",
    "light_blue",
    "magenta",
    "orange",
    "white",
];

/// The colour of an item named `minecraft:<colour><suffix>`.
fn colour_name(item: &str, suffix: &str, names: &[&str; 16]) -> Option<u8> {
    let name = item.strip_prefix("minecraft:")?.strip_suffix(suffix)?;
    names.iter().position(|n| *n == name).map(|c| c as u8)
}

fn wool_colour(item: &str) -> Option<u8> {
    colour_name(item, "_wool", &WOOL)
}

fn dye_colour(item: &str) -> Option<u8> {
    colour_name(item, "_dye", &DYE).or_else(|| colour_name(item, "_wool", &DYE))
}

/// A held stack sets a colour filter: an empty hand clears it, a colour item sets it, another item leaves it
/// (`SlotColorFilter` and `SlotWoolFilter` are phantoms).
fn colour_set(
    current: Option<u8>,
    held: Option<&Stack>,
    colour_of: fn(&str) -> Option<u8>,
) -> Option<u8> {
    match held {
        None => None,
        Some(stack) => colour_of(&stack.item).or(current),
    }
}

fn animal_press(kept: &mut Kept, id: i32) {
    let mut on = match kept.settings.take() {
        Some(Filter::Animal(on)) => on,
        _ => Animals::default(),
    };
    let flag = match id {
        0 => Some(&mut on.chicken),
        1 => Some(&mut on.cow),
        2 => Some(&mut on.pig),
        3 => Some(&mut on.sheep),
        4 => Some(&mut on.wolf),
        5 => Some(&mut on.mooshroom),
        6 => Some(&mut on.other),
        _ => None,
    };
    if let Some(flag) = flag {
        *flag = !*flag;
    }
    kept.settings = Some(Filter::Animal(on));
}

fn sheep_press(kept: &mut Kept, id: i32, held: Option<&Stack>) {
    let colour = match kept.settings.take() {
        Some(Filter::Sheep(colour)) => colour,
        _ => None,
    };
    let colour = if id == 400 {
        colour_set(colour, held, wool_colour)
    } else {
        colour
    };
    kept.settings = Some(Filter::Sheep(colour));
}

fn locomotive_press(kept: &mut Kept, id: i32, held: Option<&Stack>) {
    let mut colours = match kept.settings.take() {
        Some(Filter::Locomotive(colours)) => colours,
        _ => [None, None],
    };
    if id / 100 == 4
        && let Some(cell) = colours.get_mut(slot_of(id))
    {
        *cell = colour_set(*cell, held, dye_colour);
    }
    kept.settings = Some(Filter::Locomotive(colours));
}

fn train_press(kept: &mut Kept, id: i32) {
    let size = match kept.settings.take() {
        Some(Filter::Train(size)) => size,
        _ => 5,
    };
    let step = match id {
        0 => -10,
        1 => -1,
        2 => 1,
        3 => 10,
        _ => 0,
    };
    kept.settings = Some(Filter::Train((i64::from(size) + step).max(1) as u32));
}

/// Profession buttons rotate the profession (the five built-in ones; modded professions are not cycled);
/// mode buttons set the mode with it.
fn villager_press(kept: &mut Kept, id: i32) {
    let mode = match kept.settings.take() {
        Some(Filter::Villager(mode)) => mode,
        _ => Villagers::Any,
    };
    let p = kept.profession;
    kept.profession = match id {
        0 => (p + 4) % 5,
        1 => (p + 1) % 5,
        _ => p,
    };
    let p = kept.profession;
    let mode = match (id, mode) {
        (2, _) => Villagers::Any,
        (3, _) => Villagers::None,
        (4, _) => Villagers::Equals(p),
        (5, _) => Villagers::Not(p),
        (_, Villagers::Equals(_)) => Villagers::Equals(p),
        (_, Villagers::Not(_)) => Villagers::Not(p),
        (_, other) => other,
    };
    kept.settings = Some(Filter::Villager(mode));
}

fn draw_animal(event: &mut ScreenDrawV2Event<'_>, sheet: &screens::Sheet, saved: Option<Filter>) {
    let on = match saved {
        Some(Filter::Animal(on)) => on,
        _ => Animals::default(),
    };
    let flags = [
        on.chicken,
        on.cow,
        on.pig,
        on.sheep,
        on.wolf,
        on.mooshroom,
        on.other,
    ];
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    for ((rect, label), flag) in ANIMAL_TOGGLES.iter().zip(flags) {
        page.text(
            label,
            [rect[0] + 4.0, rect[1] + 6.0],
            if flag { LABEL } else { OFF_TEXT },
        );
    }
}

fn draw_sheep(
    host: &dyn ClientHost,
    event: &mut ScreenDrawV2Event<'_>,
    sheet: &screens::Sheet,
    saved: Option<Filter>,
) {
    let colour = match saved {
        Some(Filter::Sheep(colour)) => colour,
        _ => None,
    };
    if let Some(name) = colour.and_then(|c| WOOL.get(usize::from(c))) {
        icon(
            host,
            event.draw,
            event.origin,
            &format!("minecraft:{name}_wool"),
            [60.0, 24.0],
        );
    }
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    page.text("Filter", [85.0, 29.0], LABEL);
}

fn draw_locomotive(
    host: &dyn ClientHost,
    event: &mut ScreenDrawV2Event<'_>,
    sheet: &screens::Sheet,
    saved: Option<Filter>,
) {
    let colours = match saved {
        Some(Filter::Locomotive(colours)) => colours,
        _ => [None, None],
    };
    for (colour, at) in colours.into_iter().zip([[35.0, 26.0], [35.0, 52.0]]) {
        if let Some(name) = colour.and_then(|c| DYE.get(usize::from(c))) {
            icon(
                host,
                event.draw,
                event.origin,
                &format!("minecraft:{name}_dye"),
                at,
            );
        }
    }
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    page.text("Primary Color", [60.0, 31.0], LABEL);
    page.text("Secondary Color", [60.0, 57.0], LABEL);
}

fn draw_villager(event: &mut ScreenDrawV2Event<'_>, sheet: &screens::Sheet, saved: Option<Filter>) {
    let mode = match saved {
        Some(Filter::Villager(mode)) => mode,
        _ => Villagers::Any,
    };
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    page.button([10.0, 25.0, 30.0, 20.0], "<");
    page.button([135.0, 25.0, 30.0, 20.0], ">");
    let modes = [
        (
            [10.0, 55.0, 45.0, 15.0],
            "Any",
            matches!(mode, Villagers::Any),
        ),
        (
            [10.0, 75.0, 45.0, 15.0],
            "None",
            matches!(mode, Villagers::None),
        ),
        (
            [122.0, 55.0, 45.0, 15.0],
            "Equals",
            matches!(mode, Villagers::Equals(_)),
        ),
        (
            [122.0, 75.0, 45.0, 15.0],
            "Not",
            matches!(mode, Villagers::Not(_)),
        ),
    ];
    for (rect, label, on) in modes {
        page.text(
            label,
            [rect[0] + 4.0, rect[1] + 3.0],
            if on { LABEL } else { OFF_TEXT },
        );
    }
}

fn draw_train(event: &mut ScreenDrawV2Event<'_>, sheet: &screens::Sheet, saved: Option<Filter>) {
    let size = match saved {
        Some(Filter::Train(size)) => size,
        _ => 5,
    };
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    page.title(&format!("Train Size = {size}"), sheet.size[0], 25.0);
    for (rect, label) in [
        ([13.0, 50.0, 30.0, 20.0], "-10"),
        ([53.0, 50.0, 30.0, 20.0], "-1"),
        ([93.0, 50.0, 30.0, 20.0], "+1"),
        ([133.0, 50.0, 30.0, 20.0], "+10"),
    ] {
        page.button(rect, label);
    }
}

/// The text colour of an off toggle.
const OFF_TEXT: u32 = 0x0077_7777;
