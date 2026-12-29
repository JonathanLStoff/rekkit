//! The gun kicks up in its holder's view when attack is pressed, then settles.
//!
//! Only this window sees it, whether or not the server launches anything.

use crate::held_gun::is_gun;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// How far one press turns the hand up, in degrees.
const KICK: f32 = 10.0;
/// What is left of the kick after a tick.
const KEPT: f32 = 0.5;
/// Under this many degrees the hand is at rest.
const REST: f32 = 0.01;

static ANGLE: Mutex<Kick> = Mutex::new(Kick::new());

fn kick() -> MutexGuard<'static, Kick> {
    ANGLE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How far up the hand is turned, in degrees.
#[derive(Debug)]
struct Kick {
    /// At the last tick.
    from: f32,
    /// At the next one.
    to: f32,
    /// What was pressed since the last tick, to rise by from the next one on.
    pressed: f32,
}

impl Kick {
    const fn new() -> Self {
        Self {
            from: 0.0,
            to: 0.0,
            pressed: 0.0,
        }
    }

    /// Adds to what is left of an earlier kick, as in the original. The press comes before its
    /// tick's end, which must not halve it: the rise would never be drawn.
    fn press(&mut self) {
        self.pressed += KICK;
    }

    fn tick(&mut self) {
        self.from = self.to;
        self.to *= KEPT;
        if self.to < REST {
            self.to = 0.0;
        }
        self.to += std::mem::take(&mut self.pressed);
    }

    fn at(&self, partial: f32) -> f32 {
        self.from + (self.to - self.from) * partial
    }
}

/// This window's player pressed attack with a gun.
pub fn launch_pressed() {
    kick().press();
}

pub fn client_tick(host: &dyn ClientHost) {
    if host.is_paused() {
        return;
    }
    if host.local_selected_slot().is_none() {
        *kick() = Kick::new();
        return;
    }
    kick().tick();
}

/// Turns the main hand about the eye. Runs after whatever moves the hand: that offset turns too.
pub fn render_hand(host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) {
    let render = &mut *event.render;
    if render.hand != Hand::Main || !render.stack.is_some_and(|stack| is_gun(host, stack)) {
        return;
    }
    let angle = kick().at(render.partial);
    if angle == 0.0 {
        return;
    }
    render.translation = turned_up(render.translation, angle);
    render.rotation[0] += angle;
}

/// `offset` turned about the view's x axis (+y up, -z ahead), its front going up.
fn turned_up(offset: [f32; 3], degrees: f32) -> [f32; 3] {
    let [x, y, z] = offset;
    let (sin, cos) = degrees.to_radians().sin_cos();
    [x, y * cos - z * sin, y * sin + z * cos]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn through_the_tick(kick: &Kick) -> [f32; 3] {
        [0.0, 0.5, 1.0].map(|partial| kick.at(partial))
    }

    #[test]
    fn a_kick_is_whole_within_a_tick_then_halves() {
        let mut kick = Kick::new();
        kick.press();
        assert_eq!(through_the_tick(&kick), [0.0; 3]);
        // The end of the tick of the press.
        kick.tick();
        assert_eq!(through_the_tick(&kick), [0.0, 5.0, 10.0]);
        kick.tick();
        assert_eq!(through_the_tick(&kick), [10.0, 7.5, 5.0]);
        kick.tick();
        assert_eq!(through_the_tick(&kick), [5.0, 3.75, 2.5]);
    }

    #[test]
    fn the_hand_is_level_a_second_later() {
        let mut kick = Kick::new();
        kick.press();
        (0..21).for_each(|_| kick.tick());
        assert_eq!(through_the_tick(&kick), [0.0; 3]);
    }

    #[test]
    fn a_press_adds_to_what_is_left() {
        let mut kick = Kick::new();
        kick.press();
        kick.tick();
        kick.press();
        kick.tick();
        assert_eq!(through_the_tick(&kick), [10.0, 12.5, 15.0]);
    }

    #[test]
    fn the_front_goes_up() {
        let [x, y, z] = turned_up([0.0, 0.0, -1.0], KICK);
        assert!(x == 0.0 && y > 0.17 && z > -1.0, "{x} {y} {z}");
    }
}
