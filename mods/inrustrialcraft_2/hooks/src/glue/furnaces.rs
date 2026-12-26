//! The Iron Furnace (`TileEntityIronFurnace`: vanilla fuel and smelting, no EU) and the Induction
//! Furnace (`TileEntityInduction`: EU heat and two smelting pairs). Also the slot helpers the
//! other machine files share.

use super::{eu, kit};
use ic2::machine::electric;
use ic2::machine::furnaces::{
    INDUCTION_CAPACITY, INDUCTION_FUEL, INDUCTION_INPUT_A, INDUCTION_INPUT_B, INDUCTION_MAX_INPUT,
    INDUCTION_OUTPUT_A, INDUCTION_OUTPUT_B, INDUCTION_SLOTS, IRON_FUEL, IRON_INPUT, IRON_OUTPUT,
    IRON_SLOTS, InductionFurnace, InductionWork, IronFurnace, IronFurnaceWork,
};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, bridge, machine};

const IRON_TEXTURE: &str = "minecraft:textures/gui/container/furnace.png";
const INDUCTION_TEXTURE: &str = "inrustrialcraft_2:gui/gui_induction";
const FUEL_CAN: &str = "inrustrialcraft_2:filled_fuel_can";

/// The item in `slot`, if any.
pub(super) fn item_at(entity: &Entity, slot: usize) -> Option<&ItemStack> {
    entity.items.get(slot).and_then(Option::as_ref)
}

/// The id of the item in `slot`, if any.
pub(super) fn id_at(game: &Game, entity: &Entity, slot: usize) -> Option<String> {
    item_at(entity, slot).map(|item| game.item_id(item.item()))
}

/// The vanilla smelting result of one of `input`.
pub(super) fn smelted(game: &Game, input: &ItemStack) -> Option<Stack> {
    let one = Stack {
        count: 1,
        ..game.stack(input)
    };
    game.smelt(&one)
}

/// Whether `made` fits in `slot` (the room check of `canOperate`).
pub(super) fn fits(game: &Game, slot: Option<&ItemStack>, made: &Stack) -> bool {
    let output = slot.map(|item| kit::seen(game, item));
    electric::output_fits(output.as_ref(), &bridge::stack(made))
}

/// Puts `made` into `slot`: a new stack, or one more on the stack there.
pub(super) fn add_to(game: &Game, slot: &mut Option<ItemStack>, made: &Stack) {
    let mut output = slot.as_ref().map(|item| kit::seen(game, item));
    electric::add_output(&mut output, &bridge::stack(made));
    *slot = output
        .map(|stack| bridge::engine_stack(&stack))
        .and_then(|stack| game.engine(&stack));
}

/// Takes one of the item in `slot`; a container item it leaves stays in its place.
pub(super) fn consume_one(game: &Game, slot: &mut Option<ItemStack>) {
    let Some(input) = slot.take() else { return };
    *slot = match game.host.item_crafting_remainder(&input) {
        Some(left) if input.count() == 1 => Some(left),
        _ => kit::less(game, &input, 1),
    };
}

/// Burn ticks of a fuel: a filled fuel can gives twice its `value`, else the item's burn time.
fn burn_ticks(game: &Game, item: &ItemStack) -> i32 {
    if game.item_id(item.item()) != FUEL_CAN {
        return kit::burn_time(game, item);
    }
    let value = bridge::custom_data(item)
        .get("value")
        .and_then(|text| text.parse::<i32>().ok())
        .unwrap_or(0);
    value * 2
}

/// The Iron Furnace's slots as its work sees them.
struct IronSlots<'a, 'b> {
    game: &'a mut Game<'b>,
    entity: &'a mut Entity,
}

impl IronSlots<'_, '_> {
    /// The smelt that can run now: the input's result, when it fits the output.
    fn ready(&self) -> Option<Stack> {
        let made = item_at(self.entity, IRON_INPUT).and_then(|input| smelted(self.game, input))?;
        fits(self.game, item_at(self.entity, IRON_OUTPUT), &made).then_some(made)
    }
}

impl IronFurnaceWork for IronSlots<'_, '_> {
    fn fuel_ticks(&self) -> i32 {
        item_at(self.entity, IRON_FUEL).map_or(0, |fuel| burn_ticks(self.game, fuel))
    }

    fn take_fuel(&mut self) {
        if let Some(slot) = self.entity.items.get_mut(IRON_FUEL) {
            consume_one(self.game, slot);
        }
    }

    fn can_operate(&self) -> bool {
        self.ready().is_some()
    }

    fn operate(&mut self) {
        let Some(made) = self.ready() else { return };
        if let Some(slot) = self.entity.items.get_mut(IRON_OUTPUT) {
            add_to(self.game, slot, &made);
        }
        if let Some(slot) = self.entity.items.get_mut(IRON_INPUT) {
            consume_one(self.game, slot);
        }
    }
}

/// `TileEntityIronFurnace#g`, with the slots as the work.
fn tick_iron(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<IronFurnace>(&entity.nbt).unwrap_or_default();
    let mut work = IronSlots { game, entity };
    let done = state.tick(&mut work);
    if done.active_changed {
        kit::set_active(game, pos, state.active);
    }
    let gauges = vec![state.fuel_scaled(12), state.progress_scaled(24)];
    machine::store(&mut entity.nbt, &state);
    entity.data = gauges;
}

/// The Induction Furnace's slots as its work sees them.
struct InductionSlots<'a, 'b> {
    game: &'a mut Game<'b>,
    entity: &'a mut Entity,
}

impl InductionSlots<'_, '_> {
    /// The smelt of pair `input` to `output` that can run now.
    fn ready(&self, input: usize, output: usize) -> Option<Stack> {
        let made = item_at(self.entity, input).and_then(|item| smelted(self.game, item))?;
        fits(self.game, item_at(self.entity, output), &made).then_some(made)
    }

    /// Runs one pair when it can.
    fn pair(&mut self, input: usize, output: usize) {
        let Some(made) = self.ready(input, output) else {
            return;
        };
        if let Some(slot) = self.entity.items.get_mut(output) {
            add_to(self.game, slot, &made);
        }
        if let Some(slot) = self.entity.items.get_mut(input) {
            consume_one(self.game, slot);
        }
    }
}

impl InductionWork for InductionSlots<'_, '_> {
    fn refill(&mut self, room: i32, tier: i32) -> i32 {
        let Some(slot) = self.entity.items.get_mut(INDUCTION_FUEL) else {
            return 0;
        };
        kit::discharge(
            self.game,
            slot,
            room,
            tier,
            kit::single_use(INDUCTION_CAPACITY),
        )
    }

    fn can_operate(&self) -> bool {
        self.ready(INDUCTION_INPUT_A, INDUCTION_OUTPUT_A).is_some()
            || self.ready(INDUCTION_INPUT_B, INDUCTION_OUTPUT_B).is_some()
    }

    fn operate(&mut self) {
        self.pair(INDUCTION_INPUT_A, INDUCTION_OUTPUT_A);
        self.pair(INDUCTION_INPUT_B, INDUCTION_OUTPUT_B);
    }
}

/// `TileEntityInduction#g`: the buffer is the net's EU, the redstone state is the heater's cue.
fn tick_induction(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<InductionFurnace>(&entity.nbt).unwrap_or_default();
    let mut buffer = eu::load(&entity.nbt);
    buffer.capacity = INDUCTION_CAPACITY;
    buffer.max_in = INDUCTION_MAX_INPUT;
    buffer.over = 0;
    let powered = game.native_neighbor_signal(pos) > 0;
    let mut work = InductionSlots { game, entity };
    let done = state.tick(&mut buffer, powered, &mut work);
    if done.active_changed {
        kit::set_active(game, pos, state.active);
    }
    let gauges = vec![
        kit::scaled(buffer.energy, buffer.capacity, 14),
        state.progress_scaled(24),
        state.heat_percent(),
    ];
    machine::store(&mut entity.nbt, &state);
    eu::store(&mut entity.nbt, &buffer);
    entity.data = gauges;
}

/// The two furnaces of this file.
#[derive(Clone, Copy)]
enum Furnace {
    Iron,
    Induction,
}

struct FurnaceBlock(Furnace);

#[mod_api::horizon_part]
impl BlockPart for FurnaceBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for FurnaceBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        match self.0 {
            Furnace::Iron => kit::ticked(host, event, tick_iron),
            Furnace::Induction => kit::ticked(host, event, tick_induction),
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let output = match self.0 {
            Furnace::Iron => event.slot as usize == IRON_OUTPUT,
            Furnace::Induction => {
                matches!(event.slot as usize, INDUCTION_OUTPUT_A | INDUCTION_OUTPUT_B)
            }
        };
        output.then_some(false)
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(match self.0 {
            Furnace::Iron => kit::screen(&[[56.0, 17.0], [56.0, 53.0], [116.0, 35.0]]),
            Furnace::Induction => kit::screen(&[
                [47.0, 17.0],
                [63.0, 17.0],
                [56.0, 53.0],
                [113.0, 35.0],
                [131.0, 35.0],
            ]),
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        match self.0 {
            Furnace::Iron => {
                let (fuel, progress) = (at(0), at(1));
                let mut page = Page::new(event.draw, event.origin, IRON_TEXTURE, kit::SIZE);
                if fuel > 0 {
                    let h = fuel as f32;
                    page.part([56.0, 36.0 + 12.0 - h], [176.0, 12.0 - h], [14.0, h + 2.0]);
                }
                if progress > 0 {
                    page.part([79.0, 34.0], [176.0, 14.0], [progress as f32 + 1.0, 16.0]);
                }
                kit::labels(&mut page, "Iron Furnace");
            }
            Furnace::Induction => {
                let (energy, progress, heat) = (at(0), at(1), at(2));
                let mut page = Page::new(event.draw, event.origin, INDUCTION_TEXTURE, kit::SIZE);
                kit::bolt(&mut page, [56.0, 36.0], energy);
                if progress > 0 {
                    page.part([79.0, 34.0], [176.0, 14.0], [progress as f32 + 1.0, 16.0]);
                }
                page.text("Heat", [10.0, 36.0], LABEL);
                page.text(&format!("{heat}%"), [10.0, 44.0], LABEL);
                kit::labels(&mut page, "Induction Furnace");
            }
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, furnace) in [
        ("iron_furnace", Furnace::Iron),
        ("induction_furnace", Furnace::Induction),
    ] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, FurnaceBlock(furnace)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        match furnace {
            Furnace::Iron => kit::container(
                r,
                name,
                IRON_SLOTS,
                [&[IRON_FUEL], &[IRON_INPUT], &[IRON_OUTPUT]],
            ),
            Furnace::Induction => {
                eu::joins(r, &entity, eu::everywhere);
                kit::container(
                    r,
                    name,
                    INDUCTION_SLOTS,
                    [
                        &[INDUCTION_FUEL],
                        &[INDUCTION_INPUT_A, INDUCTION_INPUT_B],
                        &[INDUCTION_OUTPUT_A, INDUCTION_OUTPUT_B],
                    ],
                );
            }
        }
    }
}
