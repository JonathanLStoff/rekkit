//! The attack and use keys, told to the server: the gun has no keys of its own.
//!
//! The window sends one byte for each press or release that counts; the server looks at the
//! main hand again before it does anything.

use crate::gun::{try_grab, try_launch};
use crate::held::holding;
use crate::held_gun::{SUPERCHARGED, is_gun, local_holds_gun};
use crate::hold;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const ATTACK: &str = "key.attack";
const USE: &str = "key.use";

const LAUNCH: u8 = 1;
const GRAB_OR_DROP: u8 = 2;
const STOP_PULLING: u8 = 3;

/// `LAUNCH`, `GRAB_OR_DROP` or `STOP_PULLING`; the server ignores any other code.
#[derive(PayloadCodec)]
struct Key {
    code: u8,
}

static SENDER: OnceLock<ToServer<Key>> = OnceLock::new();

/// What this window knows of the two keys.
#[derive(Debug, Default)]
struct Keys {
    attack: bool,
    using: bool,
    /// A press of use was sent and its release was not.
    use_sent: bool,
    /// A screen was open at the last tick.
    screen: bool,
}

impl Keys {
    /// A key changes or repeats with no screen open: the code to send, if any.
    fn change(&mut self, mapping: &str, pressed: bool, gun: bool) -> Option<u8> {
        let (down, code) = match mapping {
            ATTACK => (&mut self.attack, LAUNCH),
            USE => (&mut self.using, GRAB_OR_DROP),
            _ => return None,
        };
        let was = std::mem::replace(down, pressed);
        if was == pressed {
            return None;
        }
        if !pressed {
            return (code == GRAB_OR_DROP).then(|| self.release()).flatten();
        }
        if !gun || self.screen {
            return None;
        }
        self.use_sent |= code == GRAB_OR_DROP;
        Some(code)
    }

    /// Once a tick. Keys are not told while a screen is open, so `attack` and `using`, whether
    /// they are down now, are taken over then: one kept down until it closes is no new press.
    fn tick(&mut self, screen: bool, attack: bool, using: bool) -> Option<u8> {
        if screen || self.screen {
            self.attack = attack;
            self.using = using;
        }
        self.screen = screen;
        if screen { self.release() } else { None }
    }

    fn release(&mut self) -> Option<u8> {
        std::mem::take(&mut self.use_sent).then_some(STOP_PULLING)
    }
}

fn keys() -> MutexGuard<'static, Keys> {
    static KEYS: Mutex<Keys> = Mutex::new(Keys {
        attack: false,
        using: false,
        use_sent: false,
        screen: false,
    });
    KEYS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let mut payloads = r.payload_handlers();
    let mut play = payloads.registrar("1");
    let sender =
        play.play_to_server_typed::<Key>(PayloadId("gravity_gun:key".into()), |key, cx| {
            let player = cx.player().map_err(|error| format!("{error:?}"))?;
            let host = cx.server_host().map_err(|error| format!("{error:?}"))?;
            handle(host, player.entity(), key.code);
            Ok(())
        });
    let _ = SENDER.set(sender);
}

/// Does what `player`'s key asks for.
fn handle(host: &mut dyn ServerHost, player: EntityRef, code: u8) {
    let Some(uuid) = player.uuid(host) else {
        return;
    };
    if code == STOP_PULLING {
        holding().pulling.remove(&uuid);
        return;
    }
    let gun = host
        .living(player)
        .and_then(|living| living.equipment(&*host, EquipmentSlot::MainHand))
        .filter(|stack| is_gun(&*host, stack));
    let Some(gun) = gun else {
        return;
    };
    match code {
        LAUNCH => {
            let supercharged = gun.item().id(&*host) == SUPERCHARGED;
            try_launch(host, player, supercharged);
        }
        GRAB_OR_DROP => {
            // Its own statement: the lock must be free again before the game is asked anything.
            let holds = holding().held_by(uuid).is_some();
            if holds {
                hold::drop(host, player, true);
            } else {
                try_grab(host, player);
            }
        }
        _ => {}
    }
}

/// Never cancels: `held_gun` is what stops the normal clicks.
pub fn key_mapping_pre(host: &mut dyn ClientHost, event: &KeyMappingPreEvent<'_>) -> Flow {
    if event.mapping == ATTACK || event.mapping == USE {
        let gun = local_holds_gun(&*host);
        let code = keys().change(event.mapping, event.pressed, gun);
        if code == Some(LAUNCH) {
            launch_pressed(host);
        }
        send(host, code);
    }
    Flow::Continue
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let screen = host.current_screen().is_some();
    let down = |mapping| matches!(host.mapping_physical_down(mapping), Ok(Some(true)));
    let (attack, using) = (down(ATTACK), down(USE));
    let code = keys().tick(screen, attack, using);
    send(host, code);
}

/// This window's player pressed attack with a gun, before the server hears of it: the view's
/// kick starts here. It comes also when the launch then fails, as in the original.
fn launch_pressed(_host: &mut dyn ClientHost) {}

fn send(host: &mut dyn ClientHost, code: Option<u8>) {
    if let (Some(code), Some(sender)) = (code, SENDER.get())
        && let Err(error) = sender.send(host, &Key { code })
    {
        log::debug!("the gun's key {code} was not sent: {error:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_counts_once_however_long_it_is_held() {
        let mut keys = Keys::default();
        assert_eq!(keys.change(ATTACK, true, true), Some(LAUNCH));
        assert_eq!(keys.change(ATTACK, true, true), None);
        assert_eq!(keys.change(ATTACK, false, true), None);
        assert_eq!(keys.change(ATTACK, true, true), Some(LAUNCH));

        assert_eq!(keys.change(USE, true, true), Some(GRAB_OR_DROP));
        assert_eq!(keys.change(USE, true, true), None);
        assert_eq!(keys.change(USE, false, true), Some(STOP_PULLING));
        assert_eq!(keys.change(USE, false, true), None);
    }

    #[test]
    fn nothing_is_sent_without_a_gun_or_for_another_key() {
        let mut keys = Keys::default();
        assert_eq!(keys.change(ATTACK, true, false), None);
        assert_eq!(keys.change(USE, true, false), None);
        // The gun comes into the hand with both still down.
        assert_eq!(keys.change(USE, true, true), None);
        assert_eq!(keys.change(USE, false, true), None);
        assert_eq!(keys.change("key.jump", true, true), None);
    }

    #[test]
    fn a_screen_ends_the_pull_once() {
        let mut keys = Keys::default();
        keys.change(USE, true, true);
        assert_eq!(keys.tick(false, false, true), None);
        assert_eq!(keys.tick(true, false, true), Some(STOP_PULLING));
        assert_eq!(keys.tick(true, false, true), None);
        // Still down when it closes: a repeat is no new press.
        assert_eq!(keys.tick(false, false, true), None);
        assert_eq!(keys.change(USE, true, true), None);
        assert_eq!(keys.change(USE, false, true), None);
        assert_eq!(keys.change(USE, true, true), Some(GRAB_OR_DROP));
    }

    #[test]
    fn a_release_under_a_screen_is_noticed() {
        let mut keys = Keys::default();
        keys.change(ATTACK, true, true);
        keys.tick(true, false, false);
        keys.tick(false, false, false);
        assert_eq!(keys.change(ATTACK, true, true), Some(LAUNCH));
    }

    #[test]
    fn a_press_right_after_a_screen_does_nothing() {
        let mut keys = Keys::default();
        keys.tick(true, false, false);
        assert_eq!(keys.change(USE, true, true), None);
        assert_eq!(keys.tick(false, false, true), None);
        assert_eq!(keys.change(USE, false, true), None);
        assert_eq!(keys.change(USE, true, true), Some(GRAB_OR_DROP));
    }
}
