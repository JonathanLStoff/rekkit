//! What holds a flail's ball to its owner. The ball is not saved, and goes with its owner.

use crate::flight::Shot;
use crate::{add_scaled, length, look, sub, V3};

/// The ball's owner, as it stands this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Owner {
    pub feet: V3,
    pub yaw: f64,
    pub pitch: f64,
    /// Holds a flail of the kind that threw the ball, not necessarily the same one. True for a mob.
    pub holds_flail: bool,
}

impl Owner {
    /// The point the ball hangs from: 2 ahead, 27 degrees to the side, 0.4 above the feet.
    pub fn point(&self) -> V3 {
        let ahead = look(self.yaw + 27.0, self.pitch);
        [
            self.feet[0] + ahead[0] * 2.0,
            self.feet[1] + 0.4,
            self.feet[2] + ahead[2] * 2.0,
        ]
    }
}

/// A new throw makes a new ball with a new tether; the owner's old ball goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tether {
    pub swinging: bool,
}

impl Default for Tether {
    fn default() -> Self {
        Self { swinging: true }
    }
}

impl Tether {
    /// Draws the ball to its point, if the swing is over or the ball is too far out.
    pub fn pull(&mut self, ball: &mut Shot, owner: &Owner) {
        let point = owner.point();
        let way = sub(point, ball.pos);
        let far = length(way);
        if far > 3.0 {
            ball.pos = point;
        } else if far > 2.5 {
            self.swinging = false;
        }
        if !self.swinging {
            ball.vel = way.map(|axis| axis * 0.2 * far);
        }
    }

    /// Ends the ball's tick, flying or lying; false when the ball is gone. `owner` is None when
    /// it left, died or is in another world.
    pub fn end_tick(&mut self, ball: &mut Shot, owner: Option<&Owner>) -> bool {
        let Some(owner) = owner.filter(|owner| owner.holds_flail) else {
            return false;
        };
        if length(add_scaled(owner.feet, ball.pos, -1.0)) > 3.0 {
            ball.stuck = false;
            self.pull(ball, owner);
        }
        // A ball in a block lets go now and is drawn on from the next tick.
        if ball.stuck {
            ball.stuck = false;
        } else {
            self.pull(ball, owner);
        }
        true
    }
}
