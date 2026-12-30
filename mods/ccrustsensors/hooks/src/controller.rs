use mod_api::*;
use rekkit_hooks::{Game, bridge, machine};
use sensors::calls::Member;
use sensors::cards::{CONTROLLER_SLOT, Card};
use sensors::controller::{Button, Controller, accepts};
use sensors::network::{Kind, Spot};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{blocks, controller_peripheral, controller_screen, network, sensor};

pub const NEW: i32 = 1;
pub const DECODE: i32 = 2;
pub const ENCODE: i32 = 3;
pub const SET_OWNER: i32 = 4;

pub const SHOWN_BUTTON: usize = 0;
pub const CHANNEL: usize = 1;
pub const CARD_THERE: usize = 2;
pub const OWNER_KNOWN: usize = 3;

pub const SENSOR_NAMES: &str = "sensor_names";

const NAMES_EVERY: i64 = 10;

static PLACED: Mutex<Vec<Spot>> = Mutex::new(Vec::new());

fn placed() -> MutexGuard<'static, Vec<Spot>> {
    PLACED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _: &RegistrationContext) {
    let entity = sensor::container(r, "sensor_controller", 1, SensorController);
    controller_peripheral::register(r, &entity);
}

pub fn server_stopped() {
    placed().clear();
}

pub fn load(nbt: &Compound, items: &[Option<ItemStack>], spot: &Spot) -> Controller {
    let mut controller = saved(nbt);
    if placed().contains(spot)
        && let Some(owner) = controller.owner().map(str::to_owned)
    {
        controller.placed_by(&owner);
    }
    let stack = items.get(CONTROLLER_SLOT).and_then(Option::as_ref);
    controller.sync(stack.and_then(sensor::card_of));
    controller
}

pub fn saved(nbt: &Compound) -> Controller {
    Controller::load(|key| sensor::int(nbt, key), |key| sensor::text(nbt, key))
}

pub fn save(nbt: &mut Compound, controller: &Controller) {
    sensor::write(nbt, &controller.ints(), &controller.texts());
}

pub fn channel(game: &mut Game, pos: [i32; 3]) -> Option<u8> {
    game.native_with_mod_block_entity(pos, |entity| saved(&entity.nbt).channel())?
}

pub fn put_in_by_click(game: &mut Game, pos: [i32; 3], card: &Card) {
    game.native_with_mod_block_entity(pos, |entity| {
        let mut controller = saved(&entity.nbt);
        controller.put_in_by_click(card);
        save(&mut entity.nbt, &controller);
    });
}

pub fn members(game: &Game, channel: u8) -> Vec<Member> {
    let spots: Vec<Spot> = network::network()
        .members(channel, Kind::Sensor)
        .cloned()
        .collect();
    let member = |Spot { dimension, place }| {
        let level = game.host.level(&dimension)?;
        let data = game.host.block_entity(level, place)?.data(&*game.host)?;
        Some(Member {
            sensor: sensor::load(&data),
            dimension,
            place,
        })
    };
    spots.into_iter().filter_map(member).collect()
}

fn sign(stack: &mut ItemStack, card: &Card, owner: Option<&str>) {
    if let Some(owner) = owner
        && !bridge::custom_data(stack).is_empty()
    {
        let entry = (format!("Owner_{}", card.state()), owner.to_owned());
        bridge::set_custom_data(stack, &HashMap::from([entry]), None);
    }
}

#[derive(Clone, Copy)]
struct SensorController;

#[mod_api::horizon_part]
impl BlockPart for SensorController {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(player) = sensor::placer(host, event) else {
            return;
        };
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |entity| {
            let mut controller = saved(&entity.nbt);
            controller.placed_by(&player);
            save(&mut entity.nbt, &controller);
        });
        placed().push(sensor::spot(event.level, event.pos));
        game.sync(event.pos);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        blocks::use_item_on(host, event.click, blocks::Kind::Controller)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        blocks::use_without_item(host, event.click, blocks::Kind::Controller)
    }

    fn should_redstone_wire_connect_to(
        &self,
        _: &dyn LevelHost,
        event: &mut ShouldRedstoneWireConnectToEvent,
    ) {
        blocks::wire(event);
    }
}

#[mod_api::horizon_part]
impl MenuPart for SensorController {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = fits(event.slot, event.stack);
            event.max_stack = 1;
        }
    }

    fn menu_still_valid(&self, _: &dyn LoopContext, event: &mut MenuStillValidEvent<'_>) {
        event.valid = sensor::in_reach(event);
    }
}

fn fits(slot: usize, stack: &ItemStack) -> bool {
    sensor::card_of(stack).is_some_and(|card| accepts(slot, card.id))
}

fn forget(spot: &Spot) {
    placed().retain(|placed| placed != spot);
    controller_peripheral::forget(spot);
}

#[mod_api::horizon_part]
impl BlockEntityPart for SensorController {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        save(&mut nbt, &Controller::default());
        Some(nbt)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        sensor::enter(host, event, Kind::Controller, |nbt| saved(nbt).channel());
    }

    fn on_chunk_unloaded(&self, host: HostSide, event: &mut OnChunkUnloadedEvent<'_>) {
        if let HostSide::Server(_) = host
            && let Some(spot) = sensor::saved_spot(&event.entity.nbt, event.pos)
        {
            network::network().unload(Kind::Controller, &spot);
            forget(&spot);
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let place = [event.pos.x, event.pos.y, event.pos.z];
        if let Some(spot) = sensor::saved_spot(&event.entity.nbt, place) {
            network::network().leave(Kind::Controller, &spot);
            forget(&spot);
        }
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let entity = &mut *event.entity;
        let mut changed = sensor::eject(&mut game, pos, &mut entity.items, |slot, card| {
            accepts(slot, card.id)
        });
        let spot = sensor::spot(game.level, pos);
        let controller = load(&entity.nbt, &entity.items, &spot);

        let computers = controller_peripheral::computers(&spot, game.game_time());
        game.native_set_block_property(pos, "attached", &(computers > 0).to_string());
        let moved = game.native_set_block_property(pos, "channel", &controller.channel_state());
        if moved {
            network::network().join(Kind::Controller, &spot, controller.channel());
        }

        if moved || game.game_time().rem_euclid(NAMES_EVERY) == 0 {
            let members = controller.channel().map(|channel| members(&game, channel));
            let members = members.iter().flatten();
            let names: Vec<&str> = members.map(|member| member.sensor.name()).collect();
            if machine::put(&mut entity.nbt, SENSOR_NAMES, &names) {
                game.sync(pos);
                changed = true;
            }
        }

        let filled = entity
            .items
            .get(CONTROLLER_SLOT)
            .is_some_and(Option::is_some);
        let data = vec![
            controller.button().map_or(0, button_id),
            controller.channel().map_or(0, i32::from),
            i32::from(filled),
            i32::from(
                controller
                    .owner()
                    .is_some_and(|owner| controller.may_set_owner(owner)),
            ),
        ];
        if entity.data != data {
            entity.data = data;
            changed = true;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let slot = event.slot as usize;
        let empty = event.entity.items.get(slot).is_none_or(Option::is_none);
        Some(empty && fits(slot, event.stack))
    }

    fn menu_quick_move_v2(&self, _: &mut dyn ServerHost, _: &mut MenuQuickMoveV2Event<'_>) -> Flow {
        Flow::Cancel
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(game) = Game::new(host) else {
            return;
        };
        let spot = sensor::spot(game.level, event.context.pos);
        let entity = &mut *event.entity;
        let mut controller = load(&entity.nbt, &entity.items, &spot);
        let pressed = event.context.id;

        if pressed == SET_OWNER {
            let player = game.host.player(event.context.player);
            let player = player.and_then(|player| player.name(&*game.host));
            if player.is_some_and(|player| controller.may_set_owner(&player))
                && let Some(Some(stack)) = entity.items.get_mut(CONTROLLER_SLOT)
                && let Some(card) = sensor::card_of(stack)
            {
                sign(stack, card, controller.owner());
            }
            return;
        }

        let Some(button) = controller
            .button()
            .filter(|&button| button_id(button) == pressed)
        else {
            return;
        };
        let joined = match button {
            Button::New => controller.new_channel(network::new_channel()),
            Button::Decode => controller.decode(),
            Button::Encode => {
                encode(&mut controller, &mut entity.items);
                false
            }
        };
        if joined {
            save(&mut entity.nbt, &controller);

            network::network().join(Kind::Controller, &spot, controller.channel());
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(controller_screen::screen())
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        controller_screen::draw(host, event);
    }
}

fn button_id(button: Button) -> i32 {
    match button {
        Button::New => NEW,
        Button::Decode => DECODE,
        Button::Encode => ENCODE,
    }
}

fn encode(controller: &mut Controller, items: &mut [Option<ItemStack>]) {
    let Some(Some(stack)) = items.get_mut(CONTROLLER_SLOT) else {
        return;
    };
    let Some((card, key)) = controller
        .encode()
        .and_then(|card| Some((card, sensor::key_of(card)?)))
    else {
        return;
    };
    let mut out = ItemStack::of(key);
    if let Some(carried) = stack.components()
        && let Err(error) = out.set_components(carried.as_nbt().clone())
    {
        log::error!("a card lost its data when it was encoded: {error:?}");
    }
    sign(&mut out, card, controller.owner());
    *stack = out;
}
