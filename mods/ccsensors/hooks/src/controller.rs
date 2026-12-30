//! The sensor controller's block entity: its card slot, its buttons, its owner and its channel.
//!
//! The rules are `sensors::controller`. The saved data holds the channel and the owner's name; the
//! stack is the container's. Whoever changes the channel only saves it: the next tick puts the
//! block on it and shows it.

use mod_api::*;
use rekkit_hooks::{Game, bridge, machine};
use sensors::calls::Member;
use sensors::cards::{CONTROLLER_SLOT, Card};
use sensors::controller::{Button, Controller, accepts};
use sensors::network::{Kind, Spot};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{blocks, controller_peripheral, controller_screen, network, sensor};

/// The menu's button ids. A channel button's id is also what the menu shows it by.
pub const NEW: i32 = 1;
pub const DECODE: i32 = 2;
pub const ENCODE: i32 = 3;
pub const SET_OWNER: i32 = 4;

/// The menu's data slots: the id of the channel button that shows, or 0; the channel, or 0; 1 with
/// a card in the slot; 1 while the owning player is known.
pub const SHOWN_BUTTON: usize = 0;
pub const CHANNEL: usize = 1;
pub const CARD_THERE: usize = 2;
pub const OWNER_KNOWN: usize = 3;

/// The name of every sensor on the channel, the first joined first, kept in the block entity's data
/// for the screen.
pub const SENSOR_NAMES: &str = "sensor_names";
/// How many ticks the screen's sensor names may be old.
const NAMES_EVERY: i64 = 10;

/// The controllers placed since they were last loaded. The original forgets the owning player, but
/// not the name, on a load, so this is never saved.
static PLACED: Mutex<Vec<Spot>> = Mutex::new(Vec::new());

fn placed() -> MutexGuard<'static, Vec<Spot>> {
    PLACED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _: &RegistrationContext) {
    let entity = sensor::container(r, "sensor_controller", 1, SensorController);
    controller_peripheral::register(r, &entity);
}

/// The world closed: nobody in the next has placed anything yet.
pub fn server_stopped() {
    placed().clear();
}

/// The controller at `spot`, from its block entity's data and the stacks in it.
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

/// Writes the controller's own values into its block entity's data.
pub fn save(nbt: &mut Compound, controller: &Controller) {
    sensor::write(nbt, &controller.ints(), &controller.texts());
}

/// The channel of the controller at `pos`.
pub fn channel(game: &mut Game, pos: [i32; 3]) -> Option<u8> {
    game.native_with_mod_block_entity(pos, |entity| saved(&entity.nbt).channel())?
}

/// A click put `card` in the controller at `pos`: unlike one put in through the screen, it sets
/// the channel.
pub fn put_in_by_click(game: &mut Game, pos: [i32; 3], card: &Card) {
    game.native_with_mod_block_entity(pos, |entity| {
        let mut controller = saved(&entity.nbt);
        controller.put_in_by_click(card);
        save(&mut entity.nbt, &controller);
    });
}

/// The loaded sensors on `channel`, the first joined first.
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

/// Puts the owner on a card. As in the original only one that carries data already takes it, so a
/// plain card still stacks.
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

/// Whether a card may be put in `slot` by hand, a pipe or a hopper.
fn fits(slot: usize, stack: &ItemStack) -> bool {
    sensor::card_of(stack).is_some_and(|card| accepts(slot, card.id))
}

/// It left the world, by an unload or for good.
fn leave(nbt: &Compound, place: [i32; 3]) {
    if let Some(spot) = sensor::leave(nbt, place, Kind::Controller) {
        placed().retain(|placed| *placed != spot);
        controller_peripheral::forget(&spot);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SensorController {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        save(&mut nbt, &Controller::default());
        Some(nbt)
    }

    /// The screen's copy: the owner and the sensors' names.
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
        if let HostSide::Server(_) = host {
            leave(&event.entity.nbt, event.pos);
        }
    }

    /// The card itself scatters with the container.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        leave(&event.entity.nbt, [event.pos.x, event.pos.y, event.pos.z]);
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// The one place that follows every change of the slot and the channel: the block's look, the
    /// channel list and what an open screen shows.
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
        // shortcut: kept up while no screen is open too; ask for the block's viewers if many
        // controllers on crowded channels ever cost time.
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

    /// The one-card limit is here too, since a container's slots have no limit of their own.
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let slot = event.slot as usize;
        let empty = event.entity.items.get(slot).is_some_and(Option::is_none);
        Some(empty && fits(slot, event.stack))
    }

    /// A shift-click moves nothing, in or out.
    fn menu_quick_move_v2(&self, _: &mut dyn ServerHost, _: &mut MenuQuickMoveV2Event<'_>) -> Flow {
        Flow::Cancel
    }

    /// Asked only for the menu the player has open. A press counts only while its button shows.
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
            // At once, or a second New in the same tick would give the same channel.
            network::network().join(Kind::Controller, &spot, controller.channel());
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(controller_screen::screen())
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        controller_screen::click(host, event)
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

/// Turns the blank card in the slot into one of the controller's channel, which keeps what else
/// the stack carried.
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
