use crate::frequency::Frequency;

pub const REQUIRED_WATTS: f64 = 8.0;

pub const MAX_RANGE: i32 = 30;

pub const DEFAULT_RANGE: i32 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    All,

    Players,

    Mobs,
}

impl Mode {
    #[must_use]
    pub fn from_id(id: u8) -> Self {
        match id {
            1 => Self::Players,
            2 => Self::Mobs,
            _ => Self::All,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    Player { disrupters: Vec<Frequency> },

    Mob,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Living {
    pub min: [f64; 3],

    pub max: [f64; 3],

    pub who: Who,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detector {
    pub frequency: Frequency,

    pub mode: Mode,

    pub inverted: bool,

    pub min: [i32; 3],

    pub max: [i32; 3],
}

impl Default for Detector {
    fn default() -> Self {
        Self {
            frequency: 0,
            mode: Mode::All,
            inverted: false,
            min: [DEFAULT_RANGE; 3],
            max: [DEFAULT_RANGE; 3],
        }
    }
}

impl Detector {
    #[must_use]
    pub fn powered(&self, pos: [i32; 3], watts: f64, disabled: bool, bodies: &[Living]) -> bool {
        if disabled || watts < REQUIRED_WATTS {
            return false;
        }
        let (lo, hi) = self.region(pos);
        bodies
            .iter()
            .filter(|b| (0..3).all(|a| b.min[a] < hi[a] && b.max[a] > lo[a]))
            .any(|b| self.catches(&b.who))
    }

    fn region(&self, pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
        let lo = [0, 1, 2].map(|a| f64::from(pos[a] - self.min[a]));
        let hi = [0, 1, 2].map(|a| f64::from(pos[a] + self.max[a]) + 1.0);
        (lo, hi)
    }

    fn catches(&self, who: &Who) -> bool {
        match who {
            Who::Player { disrupters } if self.mode != Mode::Mobs => {
                disrupters.contains(&self.frequency) == self.inverted
            }
            Who::Player { .. } => false,
            Who::Mob => !self.inverted && self.mode != Mode::Players,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mob(x: f64) -> Living {
        Living {
            min: [x, 64.0, 0.0],
            max: [x + 1.0, 66.0, 1.0],
            who: Who::Mob,
        }
    }

    #[test]
    fn needs_watts_and_a_body_in_the_box() {
        let d = Detector::default();
        assert!(d.powered([0, 64, 0], 8.0, false, &[mob(5.0)]));
        assert!(!d.powered([0, 64, 0], 7.9, false, &[mob(5.0)]));
        assert!(!d.powered([0, 64, 0], 8.0, false, &[mob(20.0)]));
        assert!(!d.powered([0, 64, 0], 8.0, true, &[mob(5.0)]));
    }

    #[test]
    fn a_safe_disrupter_clears_a_player_only_when_inverted() {
        let carrying = Who::Player {
            disrupters: vec![7],
        };
        let bare = Who::Player { disrupters: vec![] };
        let mut d = Detector {
            frequency: 7,
            ..Detector::default()
        };
        assert!(!d.catches(&carrying) && d.catches(&bare));
        d.inverted = true;
        assert!(d.catches(&carrying) && !d.catches(&bare) && !d.catches(&Who::Mob));
    }
}
