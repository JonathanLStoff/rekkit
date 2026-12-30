use serde::{Deserialize, Serialize};

use crate::blasts::{Name, Pos};

const GROUNDED_TICKS: u32 = 20;

const LAST_TICK: u32 = 2400;

const MAX_HEIGHT: f64 = 400.0;

const HURT_SPEED: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Check {
    pub listed: bool,

    pub multiblock: bool,

    pub piston: bool,

    pub moving_fluid: bool,
}

impl Check {
    fn lost(self, y: f64) -> bool {
        !self.listed || self.multiblock || self.piston || self.moving_fluid || y > MAX_HEIGHT
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pre {
    Lost,

    Move { motion_y: f64, push_out: bool },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fate {
    Fly,

    Land(Landing),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Landing {
    pub pos: Pos,

    pub id: Name,

    pub metadata: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub metadata: i32,

    #[serde(rename = "blockID")]
    pub block_id: Name,

    pub gravity: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FlyingBlock {
    pub block: Name,

    pub metadata: i32,

    pub gravity: f32,

    pub yaw_change: f32,

    pub pitch_change: f32,

    pub yaw: f32,

    pub pitch: f32,

    pub age: u32,
}

impl FlyingBlock {
    #[must_use]
    pub fn new(block: Name, metadata: i32, gravity: f32, spin: [f32; 2]) -> Self {
        Self {
            block,
            metadata,
            gravity,
            yaw_change: spin[0],
            pitch_change: spin[1],
            yaw: 0.0,
            pitch: 0.0,
            age: 0,
        }
    }

    #[must_use]
    pub fn from_saved(saved: Saved) -> Self {
        Self::new(saved.block_id, saved.metadata, saved.gravity, [0.0; 2])
    }

    #[must_use]
    pub fn saved(&self) -> Saved {
        Saved {
            metadata: self.metadata,
            block_id: self.block.clone(),
            gravity: self.gravity,
        }
    }

    pub fn before_move(&self, check: Check, y: f64, motion_y: f64, collided: bool) -> Pre {
        if check.lost(y) {
            return Pre::Lost;
        }
        Pre::Move {
            motion_y: motion_y - f64::from(self.gravity),
            push_out: collided,
        }
    }

    pub fn after_move(&mut self, pos: [f64; 3], on_ground: bool) -> Fate {
        if self.yaw_change > 0.0 {
            self.yaw += self.yaw_change;
            self.yaw_change -= 2.0;
        }
        if self.pitch_change > 0.0 {
            self.pitch += self.pitch_change;
            self.pitch_change -= 2.0;
        }
        if (!on_ground || self.age <= GROUNDED_TICKS) && self.age <= LAST_TICK {
            self.age += 1;
            return Fate::Fly;
        }
        Fate::Land(Landing {
            pos: pos.map(|k| k.floor() as i32),
            id: self.block.clone(),
            metadata: self.metadata,
        })
    }
}

#[must_use]
pub fn impact_damage(living: bool, fluid: bool, motion: [f64; 3]) -> Option<i32> {
    let fast = motion.iter().any(|m| *m > HURT_SPEED);
    if !living || fluid || !fast {
        return None;
    }
    Some((1.2 * motion.iter().map(|m| m.abs()).sum::<f64>()) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed() -> Check {
        Check {
            listed: true,
            ..Check::default()
        }
    }

    #[test]
    fn a_grounded_block_lands_on_the_22nd_tick() {
        let mut block = FlyingBlock::new("minecraft:stone".into(), 0, 0.0, [0.0; 2]);
        let mut tick = 0;
        loop {
            tick += 1;
            let _ = block.before_move(listed(), 64.0, 0.0, false);
            if matches!(block.after_move([0.0; 3], true), Fate::Land(_)) {
                break;
            }
        }
        assert_eq!(tick, 22);
    }

    #[test]
    fn an_unlisted_block_or_one_above_400_is_lost() {
        let block = FlyingBlock::new("minecraft:stone".into(), 0, 0.045, [0.0; 2]);
        assert_eq!(
            block.before_move(Check::default(), 64.0, 0.0, false),
            Pre::Lost
        );
        assert_eq!(block.before_move(listed(), 401.0, 0.0, false), Pre::Lost);
    }

    #[test]
    fn impact_hurts_living_bodies_only_when_fast_and_not_in_a_fluid() {
        assert_eq!(impact_damage(true, false, [3.0, 0.0, 0.0]), Some(3));
        assert_eq!(impact_damage(false, false, [3.0, 0.0, 0.0]), None);
        assert_eq!(impact_damage(true, true, [3.0, 0.0, 0.0]), None);
        assert_eq!(impact_damage(true, false, [2.0, 2.0, 2.0]), None);
    }
}
