//! The two blocks: clicks, wire and dust. The rules of a click are `sensors::cards::click`.
//!
//! What comes out of a broken block needs no hook: the loot table gives the block, the container
//! scatters its cards.

use mod_api::*;
use rekkit_hooks::Game;
use sensors::cards::{self, Clicked, Outcome, SENSOR_MODULE_SLOT, SENSOR_TRANSMITTER_SLOT};
use std::sync::OnceLock;

use crate::{controller, sensor};

/// Which of the two blocks was clicked.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Sensor,
    Controller,
}

struct Keys {
    sensor: BlockKey,
    controller: BlockKey,
    dust: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// The dust's colour: yellow, as the original's red of 0 is drawn as 1.
const YELLOW: [f32; 3] = [1.0, 1.0, 0.0];
/// One animate tick in this many shows a grain of dust.
const DUST_EVERY: i32 = 16;

pub fn register(r: &mut dyn Registrar, _: &RegistrationContext) {
    let _ = KEYS.set(Keys {
        sensor: r.block_key("ccsensors:remote_sensor"),
        controller: r.block_key("ccsensors:sensor_controller"),
        dust: r.particle_key("minecraft:dust"),
    });
}

/// Tells the clicking client that the block takes the click, which it cannot know by itself: it
/// would show a held block as placed and click again with the other hand. The click still goes to
/// the server, where [`use_item_on`] answers it.
pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Client(host) = host else {
        return;
    };
    let Some(keys) = KEYS.get() else {
        return;
    };
    let level = host.client_session().client_level();
    let state = level.and_then(|level| level.block_state(host, event.click.pos));
    let block = state.map(|state| state.block());
    if block != Some(keys.sensor) && block != Some(keys.controller) {
        return;
    }
    // Sneaking places the held block against it, as against any machine.
    let sneaking = host
        .local_player()
        .and_then(|player| player.is_secondary_use_active(host));
    if sneaking != Some(true) {
        event.cancelled = true;
        *event.cancellation_result = InteractionResult::Success;
    }
}

/// A click with something in the hand, on the server. It is always used up: nothing is placed.
pub fn use_item_on(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    kind: Kind,
) -> Option<InteractionResult> {
    // The main hand's click was taken already.
    if click.hand != Hand::Main {
        return Some(InteractionResult::Consume);
    }
    clicked(host, click, click.stack, kind)
}

/// A click with an empty hand, on the server.
pub fn use_without_item(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    kind: Kind,
) -> Option<InteractionResult> {
    clicked(host, click, None, kind)
}

fn clicked(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
    kind: Kind,
) -> Option<InteractionResult> {
    let pos = click.pos;
    let mut game = Game::new(host)?.with_player(click.player, held);
    let empty = |slot: usize| game.item_slot(pos, slot as u32).is_none();
    let block = match kind {
        Kind::Sensor => Clicked::Sensor {
            module_empty: empty(SENSOR_MODULE_SLOT),
            transmitter_empty: empty(SENSOR_TRANSMITTER_SLOT),
        },
        Kind::Controller => Clicked::Controller {
            slot_empty: empty(cards::CONTROLLER_SLOT),
            channel: controller::channel(&mut game, pos),
        },
    };
    match (cards::click(held.and_then(sensor::card_of), block), held) {
        (Outcome::PutIn { slot, chat }, Some(held)) => {
            put_in(&mut game, pos, slot, held, kind, chat.as_deref());
        }
        (Outcome::Encode(card), Some(_)) => {
            if let Some(mut stack) = game.held().cloned() {
                stack.item = card.id.to_owned();
                game.set_held(&stack);
            }
        }
        (Outcome::OpenScreen, _) => {
            if let Some(player) = game.host.player(click.player) {
                game.open_menu(pos, player);
            }
        }
        _ => {}
    }
    Some(InteractionResult::Success)
}

/// Moves one held card into the slot, in creative too. The block's next tick shows it.
fn put_in(
    game: &mut Game,
    pos: [i32; 3],
    slot: usize,
    held: &ItemStack,
    kind: Kind,
    chat: Option<&str>,
) {
    let one = ItemResource::of(held).to_stack(1);
    if one.is_none() || !game.set_item_slot(pos, slot as u32, one) {
        return;
    }
    take_one(game);
    if kind == Kind::Controller
        && let Some(card) = sensor::card_of(held)
    {
        controller::put_in_by_click(game, pos, card);
    }
    if let Some(chat) = chat {
        game.native_chat(chat);
    }
}

/// `Game::consume_held` would leave a creative player's stack whole.
fn take_one(game: &mut Game) {
    let hand = EquipmentSlot::MainHand;
    let living = game
        .player()
        .and_then(|player| game.host.player(player))
        .and_then(|player| game.host.living(player.entity()));
    let Some(living) = living else {
        return;
    };
    let left = living
        .equipment(&*game.host, hand)
        .and_then(|stack| stack.shrink(1));
    if let Err(error) = living.set_equipment(game.host, hand, left) {
        log::error!("a card was not taken from the hand: {error:?}");
    }
}

/// Wire turns to every side of both blocks, though they neither read nor give a signal.
pub fn wire(event: &mut ShouldRedstoneWireConnectToEvent) {
    event.connected = event.direction.is_some();
}

/// The dust stands at the block's north-west corner, one block up.
fn dust(pos: [i32; 3]) -> Option<(ParticleOptions, [f64; 3])> {
    let [x, y, z] = pos.map(f64::from);
    let options = ParticleOptions::dust(KEYS.get()?.dust, YELLOW, 1.0);
    Some((options, [x, y + 1.0, z]))
}

/// A sensor's neighbour changed: one grain of dust.
pub fn neighbor_changed(level: &mut dyn LevelWriteHost, event: &NeighborChangedV2Event) {
    if let Some((options, at)) = dust([event.pos.x, event.pos.y, event.pos.z]) {
        level.send_particles(&options, None, at, [0.0; 3], 0.0, 1);
    }
}

/// A sensor's dust, one pick in [`DUST_EVERY`]; the controller has none.
pub fn block_animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    if KEYS.get().map(|keys| keys.sensor) != Some(event.state.block())
        || !matches!(event.random.next_int_bound(DUST_EVERY), Ok(0))
    {
        return;
    }
    if let Some((options, at)) = dust(event.pos) {
        host.add_particle(&options, at, [0.0; 3]);
    }
}
