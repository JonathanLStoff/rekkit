//! The Canning Machine (`TileEntityCanner`): cans food, fills fuel cans and jetpacks, presses CF
//! packs into pellets.

use super::furnaces::{add_to, consume_one, fits, id_at, item_at};
use super::{eu, kit};
use ic2::machine::canner::{
    CAPACITY, CHARGE_SLOT, Canner, CannerWork, INPUT_SLOT, MAX_INPUT, MODE_SLOT, Mode, OUTPUT_SLOT,
    SLOT_COUNT, can_kind, food_cans, fuel_value,
};
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game, Stack, bridge, machine};
use std::collections::HashMap;

const TIN: &str = "inrustrialcraft_2:tin_can";
const FILLED_TIN: &str = "inrustrialcraft_2:filled_tin_can";
const FUEL_CAN: &str = "inrustrialcraft_2:empty_fuel_can";
const FILLED_FUEL: &str = "inrustrialcraft_2:filled_fuel_can";
const JETPACK: &str = "inrustrialcraft_2:jetpack";
const CF_PACK: &str = "inrustrialcraft_2:cf_backpack";
const PELLET: &str = "inrustrialcraft_2:cf_pellet";
const TEXTURE: &str = "inrustrialcraft_2:gui/gui_canner";

/// The food that leaves its bowl.
const STEW: &str = "minecraft:mushroom_stew";
/// The hunger a whole cake counts for.
const CAKE: i32 = 12;
/// The custom data that tells a filled can's kind (`can_kind`).
pub const CAN_KIND: &str = "food";

/// The hunger an item's food component restores; 0 for what is no food.
fn hunger(game: &Game, item: ItemKey) -> i32 {
    match game.host.item_default_component(item, "minecraft:food") {
        Some(Tag::Compound(food)) => match food.get(&"nutrition".into()) {
            Some(Tag::Int(hunger)) => *hunger,
            _ => 0,
        },
        _ => 0,
    }
}

/// The Canning Machine's slots as its work sees them.
struct CannerSlots<'a, 'b> {
    game: &'a mut Game<'b>,
    entity: &'a mut Entity,
}

impl CannerSlots<'_, '_> {
    /// The filled tin cans the food in slot 0 makes; `None` for what is no food.
    fn cans(&self) -> Option<Stack> {
        let food = item_at(self.entity, INPUT_SLOT)?.item();
        let id = self.game.item_id(food);
        let hunger = match id.as_str() {
            FILLED_TIN => 0,
            "minecraft:cake" => CAKE,
            _ => hunger(self.game, food),
        };
        let count = food_cans(hunger) as u32;
        let mut cans = self.game.engine(&kit::made(FILLED_TIN, 1))?;
        let kind = can_kind(&id);
        if kind != 0 {
            let kind = HashMap::from([(CAN_KIND.to_string(), kind.to_string())]);
            bridge::set_custom_data(&mut cans, &kind, None);
        }
        let can = self.game.stack(&cans);
        (count > 0).then_some(Stack { count, ..can })
    }

    /// The fuel can or jetpack the fuel mode makes at the end.
    fn fuel_made(&self, quality: i32) -> Option<ItemStack> {
        let tool = item_at(self.entity, MODE_SLOT).map(|item| self.game.stack(item))?;
        if tool.item == FUEL_CAN {
            let mut filled = self.game.engine(&kit::made(FILLED_FUEL, 1))?;
            let value = HashMap::from([("value".to_string(), quality.to_string())]);
            bridge::set_custom_data(&mut filled, &value, None);
            Some(filled)
        } else {
            let jetpack = Stack {
                damage: tool.damage.saturating_sub(quality.max(0) as u32).max(1),
                ..kit::made(JETPACK, 1)
            };
            self.game.engine(&jetpack)
        }
    }

    /// One input is used up by an operation.
    fn consume_input(&mut self) {
        let stew = id_at(self.game, self.entity, INPUT_SLOT).as_deref() == Some(STEW);
        if let Some(input) = self.entity.items.get_mut(INPUT_SLOT) {
            consume_one(self.game, input);
            if stew && input.is_none() {
                *input = self.game.engine(&kit::made("minecraft:bowl", 1));
            }
        }
    }

    /// The last step of the fuel mode: the empty can goes and the filled one comes out; a jetpack
    /// is replaced by one with less damage.
    fn finish_fuel(&mut self, quality: i32) {
        let Some(made) = self.fuel_made(quality) else {
            return;
        };
        let empty_can = id_at(self.game, self.entity, MODE_SLOT).as_deref() == Some(FUEL_CAN);
        if let Some(tool) = self.entity.items.get_mut(MODE_SLOT) {
            *tool = tool
                .take()
                .filter(|_| empty_can)
                .and_then(|tool| kit::less(self.game, &tool, 1));
        }
        if let Some(output) = self.entity.items.get_mut(OUTPUT_SLOT) {
            *output = Some(made);
        }
    }

    /// One pellet step: the CF pack loses 2 damage; spent, it moves to the output.
    fn press(&mut self) {
        let Some(pack) = item_at(self.entity, MODE_SLOT).map(|item| self.game.stack(item)) else {
            return;
        };
        let damage = pack.damage - 2;
        let spent = damage <= 1 || item_at(self.entity, INPUT_SLOT).is_none();
        let Some(updated) = self.game.engine(&Stack { damage, ..pack }) else {
            return;
        };
        if spent {
            if let Some(output) = self.entity.items.get_mut(OUTPUT_SLOT) {
                *output = Some(updated);
            }
            if let Some(tool) = self.entity.items.get_mut(MODE_SLOT) {
                *tool = None;
            }
        } else if let Some(tool) = self.entity.items.get_mut(MODE_SLOT) {
            *tool = Some(updated);
        }
    }
}

impl CannerWork for CannerSlots<'_, '_> {
    fn mode(&self) -> Mode {
        match id_at(self.game, self.entity, MODE_SLOT).as_deref() {
            Some(TIN) => Mode::Food,
            Some(FUEL_CAN | JETPACK) => Mode::Fuel,
            Some(CF_PACK) => Mode::Pellets,
            _ => Mode::None,
        }
    }

    fn food(&self) -> i32 {
        self.cans().map_or(0, |cans| cans.count as i32)
    }

    fn fuel(&self, quality: i32) -> i32 {
        id_at(self.game, self.entity, INPUT_SLOT).map_or(0, |id| fuel_value(&id, quality))
    }

    fn can_operate(&self, quality: i32) -> bool {
        let output_empty = item_at(self.entity, OUTPUT_SLOT).is_none();
        match self.mode() {
            Mode::Food => {
                let Some(cans) = self.cans() else {
                    return false;
                };
                let tins = item_at(self.entity, MODE_SLOT).map_or(0, |tin| tin.count());
                cans.count <= tins && fits(self.game, item_at(self.entity, OUTPUT_SLOT), &cans)
            }
            Mode::Fuel => self.fuel(quality) > 0 && output_empty,
            Mode::Pellets => {
                let pellets = id_at(self.game, self.entity, INPUT_SLOT).as_deref() == Some(PELLET);
                let pack_ready = item_at(self.entity, MODE_SLOT)
                    .is_some_and(|pack| self.game.stack(pack).damage > 2);
                pellets && pack_ready && output_empty
            }
            Mode::None => false,
        }
    }

    fn operate(&mut self, mode: Mode, last: bool, quality: i32) {
        match mode {
            Mode::Food => {
                let Some(cans) = self.cans() else {
                    return;
                };
                if let Some(tins) = self.entity.items.get_mut(MODE_SLOT) {
                    *tins = tins
                        .take()
                        .and_then(|tin| kit::less(self.game, &tin, cans.count));
                }
                if let Some(output) = self.entity.items.get_mut(OUTPUT_SLOT) {
                    add_to(self.game, output, &cans);
                }
                self.consume_input();
            }
            Mode::Fuel => {
                self.consume_input();
                if last {
                    self.finish_fuel(quality);
                }
            }
            Mode::Pellets => {
                self.consume_input();
                self.press();
            }
            Mode::None => {}
        }
    }

    fn refill(&mut self, room: i32, tier: i32) -> i32 {
        let Some(slot) = self.entity.items.get_mut(CHARGE_SLOT) else {
            return 0;
        };
        kit::discharge(self.game, slot, room, tier, kit::single_use(CAPACITY))
    }
}

/// `TileEntityCanner#g`, with the slots as the work.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<Canner>(&entity.nbt).unwrap_or_default();
    let mut buffer = eu::load(&entity.nbt);
    buffer.capacity = CAPACITY;
    buffer.max_in = MAX_INPUT;
    buffer.over = 0;
    let mut work = CannerSlots { game, entity };
    let done = state.tick(&mut buffer, &mut work);
    let gauges = vec![
        Canner::energy_scaled(&buffer),
        state.progress_scaled(work.mode(), work.food(), 34),
    ];
    if done.active_changed {
        kit::set_active(game, pos, state.active);
    }
    machine::store(&mut entity.nbt, &state);
    eu::store(&mut entity.nbt, &buffer);
    entity.data = gauges;
}

struct CannerBlock;

#[mod_api::horizon_part]
impl BlockPart for CannerBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for CannerBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, tick);
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        (event.slot as usize == OUTPUT_SLOT).then_some(false)
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(kit::screen(&[
            [69.0, 17.0],
            [30.0, 45.0],
            [119.0, 35.0],
            [69.0, 53.0],
        ]))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let (energy, progress) = (at(0), at(1));
        let mut page = Page::new(event.draw, event.origin, TEXTURE, kit::SIZE);
        kit::bolt(&mut page, [31.0, 27.0], energy);
        if progress > 0 {
            page.part([74.0, 36.0], [176.0, 15.0], [progress as f32, 13.0]);
        }
        kit::labels(&mut page, "Canning Machine");
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("canning_machine")
        .blocks(&["canning_machine"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, CannerBlock) {
        log::error!("inrustrialcraft_2:canning_machine: {error:?}");
    }
    eu::joins(r, &entity, eu::everywhere);
    kit::container(
        r,
        "canning_machine",
        SLOT_COUNT,
        [&[MODE_SLOT], &[INPUT_SLOT], &[OUTPUT_SLOT]],
    );
}
