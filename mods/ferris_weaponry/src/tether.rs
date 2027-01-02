use crate::flight::Shot;
use crate::{add_scaled, length, look, sub, V3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Owner {
    pub feet: V3,
    pub yaw: f64,
    pub pitch: f64,

    pub holds_flail: bool,
}

impl Owner {
    pub fn point(&self) -> V3 {
        let ahead = look(self.yaw + 27.0, self.pitch);
        [
            self.feet[0] + ahead[0] * 2.0,
            self.feet[1] + 0.4,
            self.feet[2] + ahead[2] * 2.0,
        ]
    }
}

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

    pub fn end_tick(&mut self, ball: &mut Shot, owner: Option<&Owner>) -> bool {
        let Some(owner) = owner.filter(|owner| owner.holds_flail) else {
            return false;
        };
        if length(add_scaled(owner.feet, ball.pos, -1.0)) > 3.0 {
            ball.stuck = false;
            self.pull(ball, owner);
        }

        if ball.stuck {
            ball.stuck = false;
        } else {
            self.pull(ball, owner);
        }
        true
    }
}
