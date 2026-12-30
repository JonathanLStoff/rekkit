//! The auto enchanting table in the world: it drinks XP liquid and enchants what lies in it at
//! the level that was chosen.

use std::sync::{LazyLock, Mutex, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::machines::autoenchantmenttable::{
    AUTO_INPUT, AUTO_OUTPUT, AUTO_XP, DRINKS, INPUT, Known, OUTPUT, SLOTS, capacity, level_of,
};
use ox::machines::autoenchantmenttable_gui::{SETS, TABS};
use ox::machines::enchant_level::{
    EMPTY, HEIGHTS, LEAST, clamp_target_level, columns, max_level, power, xp_required,
};
use ox::machines::sides::{SideConfig, flag};
use ox::xp::tank_fluid::FluidTank;
use rekkit_hooks::game::Game;

use super::sides::{
    Sided, Way, change, drink, flags, put_out_of, send_tank, set, take_one, tank, write_flags,
    write_set, write_tank,
};
use crate::paint::paint_brush::number;
use crate::world::acts::no_screen_when_sneaking;

pub const TABLE: &str = "openblocks:autoenchantmenttable";
const TARGET: &str = "targetLevel";
const GREATEST: &str = "maxLevel";
const INPUT_SIDES: &str = SETS[0];
const XP_SIDES: &str = SETS[1];
const OUTPUT_SIDES: &str = SETS[2];

/// What the game's own table gives.
const OFFERED: &str = "minecraft:in_enchanting_table";
const BOOK: &str = "minecraft:book";
const STORED: &str = "minecraft:stored_enchantments";
const GIVES_POWER: &str = "minecraft:enchantment_power_provider";
const LETS_POWER_THROUGH: &str = "minecraft:enchantment_power_transmitter";

static OTHERS: Sided = Sided {
    slots: &[
        (INPUT, INPUT_SIDES, Way::In),
        (OUTPUT, OUTPUT_SIDES, Way::Out),
    ],
    tank: (XP_SIDES, Way::In),
    size: capacity,
};

pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("autoenchantmenttable")
        .blocks(&["autoenchantmenttable"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Table) {
        log::error!("{TABLE}: {error:?}");
        return;
    }
    OTHERS.register_fitting(r, &entity, goes_into);
    let block = r.block_key(TABLE);
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(TABLE.into()),
            inputs: vec![INPUT],
            outputs: vec![OUTPUT],
            faces: std::array::from_fn(|_| all.clone()),
        },
    );
    r.menu_part(TABLE, Rules);
    super::autoenchantmenttable_draw::register(r, block);
    super::autoenchantmenttable_screen::register(r, ctx);
}

/// What a table has besides its slots.
#[derive(Clone, PartialEq)]
pub struct State {
    pub tank: FluidTank,
    /// As in `SETS`.
    pub sets: [SideConfig; 3],
    pub flags: u8,
    pub target: i32,
    /// What the item in it can reach here, as of the last change of its slots.
    pub greatest: i32,
}

pub fn read(data: &Compound) -> State {
    State {
        tank: tank(data, capacity(ratio())),
        sets: SETS.map(|name| set(data, name)),
        flags: flags(data),
        target: clamp_target_level(number(data, TARGET).unwrap_or(LEAST)),
        greatest: number(data, GREATEST).unwrap_or(0),
    }
}

fn write(data: &mut Compound, state: &State) {
    write_tank(data, &state.tank);
    for (name, set) in SETS.into_iter().zip(&state.sets) {
        write_set(data, name, set);
    }
    write_flags(data, state.flags);
    data.insert(TARGET.into(), Tag::Int(state.target));
    data.insert(GREATEST.into(), Tag::Int(state.greatest));
}

fn ratio() -> i32 {
    settings().features.xp_to_liquid_ratio
}

/// Whether the slot may hold it (`isItemValidForSlot`).
fn goes_into(_: &dyn Host, slot: usize, stack: &ItemStack) -> bool {
    slot == INPUT && stack.enchantments().is_empty()
}

struct Rules;

#[mod_api::horizon_part]
impl MenuPart for Rules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= goes_into(host, event.slot, event.stack);
        }
    }
}

/// The slots of a table when it ticked last.
type Slots = [Option<ItemStack>; SLOTS];

/// A table's dimension and place.
type Key = (&'static str, [i32; 3]);

static SEEN: LazyLock<Mutex<Known<Key, Slots>>> = LazyLock::new(Mutex::default);

/// Whether the slots are others than a tick ago. A table that was not seen before counts from
/// empty ones.
fn slots_changed(game: &Game, pos: [i32; 3], items: &[Option<ItemStack>]) -> bool {
    let key = (game.level.dimension_id(), pos);
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    let last = seen.ticking(key, game.game_time());
    let changed = last[..] != *items;
    if changed {
        last.clone_from_slice(items);
    }
    changed
}

struct Table;

#[mod_api::horizon_part]
impl BlockPart for Table {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        no_screen_when_sneaking(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Table {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, &read(&Compound::default()));
        Some(data)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let state = read(&event.entity.nbt);
        let mut sent = Compound::default();
        write(&mut sent, &state);
        send_tank(&mut sent, &state.tank);
        Some(sent)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let before = read(&event.entity.nbt);
        let mut state = before.clone();
        let [input, output] = &mut event.entity.items[..] else {
            return;
        };
        let [input_sides, xp_sides, output_sides] = &before.sets;
        if flag(state.flags, AUTO_XP) {
            drink(&mut game, pos, xp_sides, &mut state.tank, DRINKS);
        }
        let mut changed = false;
        if flag(state.flags, AUTO_OUTPUT) {
            changed |= put_out_of(&mut game, pos, output_sides, output, 1);
        }
        if flag(state.flags, AUTO_INPUT) && input.is_none() {
            let fits = |host: &dyn Host, one: &ItemStack| goes_into(host, INPUT, one);
            *input = take_one(&mut game, pos, input_sides, fits);
            changed |= input.is_some();
        }
        let cost = xp_required(state.target, ratio());
        if output.is_none()
            && state.tank.amount_mb() >= cost
            && let Some(held) = input.as_ref()
            && let Some(made) = enchanted(&mut game, pos, held, state.target)
        {
            state.tank.drain(cost, true);
            *input = input.take().and_then(|held| held.shrink(1));
            *output = Some(made);
            changed = true;
        }

        if slots_changed(&game, pos, &event.entity.items) {
            let held = event.entity.items[INPUT].as_ref();
            let eases = held.map_or(EMPTY, |held| {
                enchantability(&*game.host, &ItemResource::of(held))
            });
            state.greatest = max_level(eases, power_at(&*game.host, game.level, pos));
        }
        if state != before {
            write(&mut event.entity.nbt, &state);
            game.sync(pos);
            changed = true;
        }
        if changed {
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let data = &mut event.entity.nbt;
        let button = event.context.id;
        let done = if let Some(level) = level_of(button) {
            data.insert(TARGET.into(), Tag::Int(level));
            true
        } else {
            change(data, &SETS, &TABS, button)
        };
        if done {
            host.block_entity_sync(event.context.pos);
        }
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        super::autoenchantmenttable_draw::tick(host, event.pos);
        super::autoenchantmenttable_screen::send(host, event.pos);
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        super::autoenchantmenttable_draw::draw(event);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        // The open book reaches a little over the block's edge.
        *event.bounds = [-0.1, 0.0, -0.1, 1.1, 1.4, 1.1];
    }
}

/// One of `held`, enchanted at `level`; None where that cannot be, or chance gave nothing.
fn enchanted(game: &mut Game, pos: [i32; 3], held: &ItemStack, level: i32) -> Option<ItemStack> {
    let item = ItemResource::of(held);
    if !item.enchantable(&*game.host) {
        return None;
    }
    let power = power_at(&*game.host, game.level, pos);
    if max_level(enchantability(&*game.host, &item), power) < level {
        return None;
    }
    let pool = Identifier::parse(OFFERED).ok()?;
    let made = match item.enchant_randomly(game.host, game.level, level, &pool) {
        Ok(made) => made?.to_stack(1)?,
        Err(error) => {
            log::error!("{TABLE}: {error:?}");
            return None;
        }
    };
    if held.item().id(&*game.host) == BOOK {
        return one_less(game, made);
    }
    Some(made)
}

/// A book that was given several enchantments loses one of them again.
fn one_less(game: &mut Game, mut book: ItemStack) -> Option<ItemStack> {
    let mut given = book.stored_enchantments();
    let count = i32::try_from(given.len()).unwrap_or(i32::MAX);
    if count < 2 {
        return Some(book);
    }
    let level = game.level;
    let drawn = level.with_random(game.host, |random| random.next_int_bound(count).ok());
    given.remove(usize::try_from(drawn.flatten().unwrap_or(0)).ok()?);
    let mut levels = Compound::default();
    for (id, level) in given {
        levels.insert(id.as_str().into(), Tag::Int(level as i32));
    }
    let mut patch = Compound::default();
    patch.insert(STORED.into(), Tag::Compound(levels));
    if let Err(error) = book.apply_components(&patch) {
        log::error!("{TABLE}: {error:?}");
        return None;
    }
    Some(book)
}

/// How easily the item is enchanted (`getItemEnchantability`), 0 for never.
fn enchantability(host: &dyn Host, item: &ItemResource) -> i32 {
    let value = ComponentId::new("minecraft:enchantable").and_then(|id| item.value(host, &id));
    match value {
        Some(Tag::Compound(value)) => number(&value, "value").unwrap_or(0),
        _ => 0,
    }
}

/// The power around the table at `pos`, counted as for the game's own table.
fn power_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> i32 {
    let shelves = columns().flat_map(|column| {
        HEIGHTS.into_iter().filter_map(move |up| {
            let at = |[x, z]: [i32; 2]| [pos[0] + x, pos[1] + up, pos[2] + z];
            let power = shelf(host, level, at(column.shelf)).filter(|power| *power != 0.0)?;
            lets_through(host, level, at(column.between)).then_some(power)
        })
    });
    power(shelves)
}

/// What the block at `at` adds to the power.
pub fn shelf(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Option<f32> {
    let state = level.block_state(host, at)?;
    // The engine does not say while a mod gives blocks a power of their own.
    host.block_states().enchant_power_bonus(state).or_else(|| {
        let gives = host.block_in_tag(state.block(), GIVES_POWER) == Some(true);
        Some(f32::from(u8::from(gives)))
    })
}

pub fn lets_through(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> bool {
    level
        .block_state(host, at)
        .is_some_and(|state| host.block_in_tag(state.block(), LETS_POWER_THROUGH) == Some(true))
}
