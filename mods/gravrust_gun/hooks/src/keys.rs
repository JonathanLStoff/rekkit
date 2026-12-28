//! The attack and use keys, told to the server: the gun has no keys of its own.
//!
//! The window sends one byte for each press or release that counts; the server looks at the
//! main hand again before it does anything. The presses come from the click input, which has
//! those of every device; they are queued there and sent when the same tick ends.

use crate::gun::{try_grab, try_launch};
use crate::held::holding;
use crate::held_gun::{SUPERCHARGED, is_gun, local_holds_gun};
use crate::hold;
use crate::kick;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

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
    /// Down at the last tick.
    attack: bool,
    using: bool,
    /// A press of use was queued and its release was not.
    use_sent: bool,
    /// A screen was open at the end of the last tick.
    screen: bool,
    /// The codes not sent yet, oldest first.
    queue: Vec<u8>,
}

/// Whether a key was pressed since the last tick. A click of a key that is not down now is a
/// press let go at once, also when the key was down before: with the game's toggle option every
/// second click ends so. The clicks of a key that stays down are its repeats.
fn pressed(down: &mut bool, now: bool, clicks: u32) -> bool {
    let was = std::mem::replace(down, now);
    if now { !was } else { clicks > 0 }
}

impl Keys {
    /// Once a tick, before `tick_end`: queues what the keys did. True if a launch was pressed.
    ///
    /// The first input after a screen only tells what is down: a key kept down until the
    /// screen closed is no new press.
    fn input(&mut self, input: &ClickInput, screen: bool, gun: bool) -> bool {
        let counts = gun && !screen && !self.screen;
        let launch = pressed(&mut self.attack, input.attack_down, input.attack_clicks) && counts;
        let grab = pressed(&mut self.using, input.use_down, input.use_clicks) && counts;
        if !self.using {
            // Of the press before, ahead of a new one.
            self.release();
        }
        if launch {
            self.queue.push(LAUNCH);
        }
        if grab {
            self.queue.push(GRAB_OR_DROP);
            self.use_sent = true;
        }
        if !self.using {
            self.release();
        }
        launch
    }

    /// The codes to send. An open screen ends the pull.
    fn tick_end(&mut self, screen: bool) -> Vec<u8> {
        self.screen = screen;
        if screen {
            self.release();
        }
        std::mem::take(&mut self.queue)
    }

    fn release(&mut self) {
        if std::mem::take(&mut self.use_sent) {
            self.queue.push(STOP_PULLING);
        }
    }
}

fn keys() -> MutexGuard<'static, Keys> {
    static KEYS: Mutex<Keys> = Mutex::new(Keys {
        attack: false,
        using: false,
        use_sent: false,
        screen: false,
        queue: Vec::new(),
    });
    KEYS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let mut payloads = r.payload_handlers();
    let mut play = payloads.registrar("1");
    let sender =
        play.play_to_server_typed::<Key>(PayloadId("gravrust_gun:key".into()), |key, cx| {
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

/// Reads the player's own clicks; `held_gun` is what takes them away from the game.
pub fn client_click_input(host: &dyn ClientHost, event: &ClientClickInputEvent) {
    // The other phase of the tick has no clicks.
    if event.held_repeat {
        return;
    }
    let screen = host.current_screen().is_some();
    let gun = local_holds_gun(host);
    if keys().input(&event.vanilla, screen, gun) {
        // Before the server hears of it: the view kicks even when the launch then fails.
        kick::launch_pressed();
    }
}

/// Runs after the tick's click input, so a press is sent in the tick it was seen.
pub fn client_tick(host: &mut dyn ClientHost) {
    let screen = host.current_screen().is_some();
    // Its own statement: the lock must be free again before anything is sent.
    let codes = keys().tick_end(screen);
    let Some(sender) = SENDER.get() else {
        return;
    };
    for code in codes {
        if let Err(error) = sender.send(host, &Key { code }) {
            log::debug!("the gun's key {code} was not sent: {error:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: (bool, u32) = (false, 0);
    const PRESSED: (bool, u32) = (true, 1);
    const HELD: (bool, u32) = (true, 0);
    const TAPPED: (bool, u32) = (false, 1);

    /// One tick without a screen; each key is whether it is down, and its clicks.
    fn tick(keys: &mut Keys, attack: (bool, u32), using: (bool, u32), gun: bool) -> Vec<u8> {
        keys.input(&input(attack, using), false, gun);
        keys.tick_end(false)
    }

    fn input(attack: (bool, u32), using: (bool, u32)) -> ClickInput {
        ClickInput {
            miss_time: 0,
            right_click_delay: 0,
            use_delay: 0,
            attack_clicks: attack.1,
            use_clicks: using.1,
            attack_down: attack.0,
            use_down: using.0,
        }
    }

    #[test]
    fn a_press_counts_once_however_long_it_is_held() {
        let mut keys = Keys::default();
        assert_eq!(tick(&mut keys, PRESSED, UP, true), [LAUNCH]);
        assert!(tick(&mut keys, HELD, UP, true).is_empty());
        // A key's repeat clicks again.
        assert!(tick(&mut keys, PRESSED, UP, true).is_empty());
        assert!(tick(&mut keys, UP, UP, true).is_empty());
        assert_eq!(tick(&mut keys, PRESSED, UP, true), [LAUNCH]);

        assert_eq!(tick(&mut keys, UP, PRESSED, true), [GRAB_OR_DROP]);
        assert!(tick(&mut keys, UP, PRESSED, true).is_empty());
        assert_eq!(tick(&mut keys, UP, UP, true), [STOP_PULLING]);
        assert!(tick(&mut keys, UP, UP, true).is_empty());
    }

    #[test]
    fn a_key_that_is_down_without_a_click_was_pressed() {
        let mut keys = Keys::default();
        assert_eq!(tick(&mut keys, HELD, HELD, true), [LAUNCH, GRAB_OR_DROP]);
    }

    #[test]
    fn a_tap_within_a_tick_is_a_press_and_a_release() {
        let mut keys = Keys::default();
        for _ in 0..2 {
            let codes = tick(&mut keys, UP, TAPPED, true);
            assert_eq!(codes, [GRAB_OR_DROP, STOP_PULLING]);
            assert_eq!(tick(&mut keys, TAPPED, UP, true), [LAUNCH]);
        }
    }

    #[test]
    fn with_the_toggle_option_every_click_acts() {
        let mut keys = Keys::default();
        for _ in 0..2 {
            assert_eq!(tick(&mut keys, PRESSED, UP, true), [LAUNCH]);
            assert!(tick(&mut keys, HELD, UP, true).is_empty());
            assert_eq!(tick(&mut keys, TAPPED, UP, true), [LAUNCH]);

            assert_eq!(tick(&mut keys, UP, PRESSED, true), [GRAB_OR_DROP]);
            assert!(tick(&mut keys, UP, HELD, true).is_empty());
            let codes = tick(&mut keys, UP, TAPPED, true);
            assert_eq!(codes, [STOP_PULLING, GRAB_OR_DROP, STOP_PULLING]);
            assert!(tick(&mut keys, UP, UP, true).is_empty());
        }
    }

    #[test]
    fn nothing_is_sent_without_a_gun() {
        let mut keys = Keys::default();
        assert!(tick(&mut keys, PRESSED, PRESSED, false).is_empty());
        // The gun comes into the hand with both still down.
        assert!(tick(&mut keys, HELD, HELD, true).is_empty());
        assert!(tick(&mut keys, UP, UP, true).is_empty());
        assert!(tick(&mut keys, TAPPED, TAPPED, false).is_empty());
    }

    #[test]
    fn the_release_is_sent_when_the_gun_is_gone() {
        let mut keys = Keys::default();
        tick(&mut keys, UP, PRESSED, true);
        assert_eq!(tick(&mut keys, UP, UP, false), [STOP_PULLING]);
    }

    #[test]
    fn only_an_attack_that_counts_kicks() {
        let mut keys = Keys::default();
        assert!(!keys.input(&input(UP, PRESSED), false, true));
        assert!(keys.input(&input(PRESSED, HELD), false, true));
        assert!(!keys.input(&input(HELD, HELD), false, true));
        assert!(!keys.input(&input(UP, UP), false, true));
        assert!(!keys.input(&input(PRESSED, UP), false, false));
    }

    #[test]
    fn inputs_wait_for_the_end_of_the_tick() {
        let mut keys = Keys::default();
        keys.input(&input(UP, PRESSED), false, true);
        keys.input(&input(UP, UP), false, true);
        assert_eq!(keys.tick_end(false), [GRAB_OR_DROP, STOP_PULLING]);
    }

    #[test]
    fn a_screen_ends_the_pull_once() {
        let mut keys = Keys::default();
        tick(&mut keys, UP, PRESSED, true);
        // No input is asked for while it is open.
        assert_eq!(keys.tick_end(true), [STOP_PULLING]);
        assert!(keys.tick_end(true).is_empty());
        // Still down when it closes.
        assert!(tick(&mut keys, UP, PRESSED, true).is_empty());
        assert!(tick(&mut keys, UP, HELD, true).is_empty());
        assert!(tick(&mut keys, UP, UP, true).is_empty());
        assert_eq!(tick(&mut keys, UP, PRESSED, true), [GRAB_OR_DROP]);
    }

    #[test]
    fn a_press_under_a_screen_does_nothing_after_it() {
        let mut keys = Keys::default();
        keys.tick_end(true);
        keys.input(&input(PRESSED, PRESSED), true, true);
        assert!(keys.tick_end(true).is_empty());
        assert!(tick(&mut keys, HELD, HELD, true).is_empty());
        assert!(tick(&mut keys, UP, UP, true).is_empty());
        assert_eq!(tick(&mut keys, PRESSED, UP, true), [LAUNCH]);
    }

    #[test]
    fn a_release_under_a_screen_is_noticed() {
        let mut keys = Keys::default();
        tick(&mut keys, PRESSED, UP, true);
        keys.tick_end(true);
        assert!(tick(&mut keys, UP, UP, true).is_empty());
        assert_eq!(tick(&mut keys, PRESSED, UP, true), [LAUNCH]);
    }
}
