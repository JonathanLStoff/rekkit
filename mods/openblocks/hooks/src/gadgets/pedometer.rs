//! The pedometer. All it does happens in its player's client; the server only plays its sound.

use mod_api::*;
use ox::gadgets::pedometer::{RESET, SLOTS, STARTED, lines, moves};
use ox::gadgets::pedometer_tracker::{Walk, place};

use super::pedometer_tracker::walk;

const PEDOMETER: &str = "openblocks:pedometer";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let pedometer = r.item_key(PEDOMETER);
    r.item_part(pedometer, Pedometer);
}

struct Pedometer;

#[mod_api::horizon_part]
impl ItemPart for Pedometer {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => used(host, event.player),
            HostSide::Client(host) => clicked(host),
        };
        // The original's click moves no hand.
        Some(InteractionResult::Consume)
    }
}

fn used(host: &mut dyn ServerHost, player: u128) -> Option<()> {
    const USE: &str = "openblocks:pedometer.use";
    let level = host.level(host.dimension())?;
    let at = host.player(player)?.entity().position(&*host)?;
    level.play_sound(host, USE, at, SoundSource::Players, 1.0, 1.0);
    None
}

fn clicked(host: &mut dyn ClientHost) -> Option<()> {
    let player = host.local_player()?.entity();
    let at = place(player.position(&*host)?);
    let time = host.clock()?.game_time;
    let mut walk = walk();
    if player.is_shift_key_down(&*host)? {
        *walk = None;
        say(host, RESET, None);
    } else if let Some(walk) = &*walk {
        let data = walk.data()?;
        let _ = host.chat_line(Text::literal(""));
        for (key, text) in lines(&data) {
            say(host, key, Some(text));
        }
    } else {
        *walk = Some(Walk::start(at, time));
        say(host, STARTED, None);
    }
    None
}

fn say(host: &mut dyn ClientHost, key: &str, argument: Option<String>) {
    let arguments = argument.into_iter().map(Text::literal).collect();
    let line = Text::translate(format!("openblocks.misc.pedometer.{key}"), arguments);
    if let Err(error) = host.chat_line(line) {
        log::error!("the pedometer's line {key} was not shown: {error:?}");
    }
}

pub fn player_tick_pre(host: &HostSide, player: PlayerRef) -> Option<()> {
    let HostSide::Client(host) = host else {
        return None;
    };
    let mut walk = walk();
    let walk = walk.as_mut()?;
    if host.local_player()? != player {
        return None;
    }
    let pedometer = host.item_key(&Identifier::parse(PEDOMETER).ok()?)?;
    let hotbar = host.local_inventory();
    let hotbar = hotbar.iter().take(SLOTS).flatten().flatten();
    let at = place(player.entity().position(&**host)?);
    let time = host.clock()?.game_time;
    for _ in hotbar.filter(|stack| stack.item() == pedometer) {
        walk.update(at, time);
    }
    None
}

pub fn register_item_models(event: &mut RegisterItemModelsEvent<'_>) {
    event.models.push(PEDOMETER.into());
}

/// Only a pedometer in a hand moves, not its picture in a slot. The game tells a client no other
/// player's speed, so theirs are still, as in the original.
pub fn item_model_update(host: &dyn ClientHost, event: &mut ItemModelUpdateEvent<'_>) {
    if event.kind != PEDOMETER {
        return;
    }
    let in_hand = matches!(
        event.display,
        ItemDisplayContext::FirstPersonLeftHand
            | ItemDisplayContext::FirstPersonRightHand
            | ItemDisplayContext::ThirdPersonLeftHand
            | ItemDisplayContext::ThirdPersonRightHand
    );
    let own = in_hand && event.owner.is_some_and(|owner| owner.is_local_player);
    let velocity = || host.local_player()?.entity().velocity(host);
    let moving = own && velocity().is_some_and(moves);
    let picture = if moving { "moving" } else { "still" };
    event.models.push(picture.into());
}
