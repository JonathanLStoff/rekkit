use serde::{Deserialize, Serialize};

use crate::explosive::Facing;

pub const REQUIRED_WATTS: f64 = 15.0;

pub const SCAN_RANGE: f64 = 500.0;

const SPIN_STEP: f64 = 0.05;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(rename = "safetyBanJing")]
    pub safety: f64,

    #[serde(rename = "alarmBanJing")]
    pub alarm: f64,

    #[serde(rename = "emitAll")]
    pub emit_all: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            safety: 50.0,
            alarm: 100.0,
            emit_all: false,
        }
    }
}

impl Settings {
    pub fn set_safety(&mut self, blocks: f64) {
        self.safety = blocks.clamp(0.0, SCAN_RANGE);
    }

    pub fn set_alarm(&mut self, blocks: f64) {
        self.alarm = blocks.clamp(0.0, SCAN_RANGE);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Contact {
    Missile {
        at: [f64; 3],
        target: Option<[f64; 3]>,
        flying: bool,
    },

    Player {
        at: [f64; 3],
        designator: bool,
    },

    Entity {
        at: [f64; 3],
    },

    Tile {
        at: [f64; 3],
    },

    Radar {
        at: [f64; 3],
        live: bool,
    },
}

fn in_reach(contact: &Contact, pos: [i32; 3]) -> bool {
    let off = |at: [f64; 3]| [0, 1, 2].map(|a| at[a] - f64::from(pos[a]));
    match contact {
        Contact::Missile { at, .. } | Contact::Entity { at } => {
            let d = off(*at);
            d[0] * d[0] + d[2] * d[2] <= SCAN_RANGE * SCAN_RANGE
        }
        Contact::Player { at, .. } => off(*at).iter().all(|d| d.abs() <= SCAN_RANGE),
        Contact::Tile { at } | Contact::Radar { at, .. } => {
            let d = off(*at);
            d[0].abs() <= SCAN_RANGE && d[2].abs() <= SCAN_RANGE
        }
    }
}

fn shows(contact: &Contact) -> bool {
    match contact {
        Contact::Missile { flying, .. } => *flying,
        Contact::Player { designator, .. } => !designator,
        Contact::Entity { .. } | Contact::Tile { .. } => true,
        Contact::Radar { live, .. } => *live,
    }
}

fn opposite(side: Facing) -> Facing {
    match side {
        Facing::Down => Facing::Up,
        Facing::Up => Facing::Down,
        Facing::North => Facing::South,
        Facing::South => Facing::North,
        Facing::West => Facing::East,
        Facing::East => Facing::West,
    }
}

fn away(pos: [i32; 3], at: [f64; 3]) -> Facing {
    let mut best = Facing::North;
    let mut best_d2 = f64::INFINITY;
    for side in [Facing::North, Facing::South, Facing::West, Facing::East] {
        let [dx, _, dz] = side.step();
        let nx = f64::from(pos[0] + dx);
        let nz = f64::from(pos[2] + dz);
        let d2 = (at[0] - nx).powi(2) + (at[2] - nz).powi(2);
        if d2 < best_d2 {
            best_d2 = d2;
            best = side;
        }
    }
    opposite(best)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Radar {
    pub settings: Settings,
    spin: f64,
    threats: Vec<[f64; 3]>,
    shown: Vec<usize>,
}

impl Radar {
    #[must_use]
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn spin(&self) -> f64 {
        self.spin
    }

    #[must_use]
    pub fn threats(&self) -> &[[f64; 3]] {
        &self.threats
    }

    #[must_use]
    pub fn shown(&self) -> &[usize] {
        &self.shown
    }

    pub fn tick(
        &mut self,
        pos: [i32; 3],
        watts: f64,
        disabled: bool,
        contacts: &[Contact],
    ) -> bool {
        if disabled {
            return false;
        }
        if watts < REQUIRED_WATTS {
            self.shown.clear();
            return false;
        }
        self.spin += SPIN_STEP;
        if self.spin > 360.0 {
            self.spin = 0.0;
        }
        self.scan(pos, contacts);
        true
    }

    fn scan(&mut self, pos: [i32; 3], contacts: &[Contact]) {
        self.threats.clear();
        self.shown.clear();
        for (i, contact) in contacts.iter().enumerate() {
            if !in_reach(contact, pos) {
                continue;
            }
            if let Contact::Missile {
                at,
                target,
                flying: true,
            } = contact
            {
                if self.is_threat(pos, *at, *target) {
                    self.threats.push(*at);
                }
            }
            if shows(contact) {
                self.shown.push(i);
            }
        }
    }

    fn is_threat(&self, pos: [i32; 3], at: [f64; 3], target: Option<[f64; 3]>) -> bool {
        let dist = |p: [f64; 3]| (p[0] - f64::from(pos[0])).hypot(p[2] - f64::from(pos[2]));
        target.is_some_and(|t| dist(at) < self.settings.alarm && dist(t) < self.settings.safety)
    }

    #[must_use]
    pub fn emits(&self, pos: [i32; 3], live: bool, side: Facing) -> bool {
        if !live || self.threats.is_empty() {
            return false;
        }
        self.settings.emit_all || self.threats.iter().any(|t| away(pos, *t) == side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn missile(at: [f64; 3], target: [f64; 3]) -> Contact {
        Contact::Missile {
            at,
            target: Some(target),
            flying: true,
        }
    }

    #[test]
    fn alarm_is_strict_on_both_ranges() {
        let r = Radar::new(Settings::default());
        assert!(r.is_threat([0, 64, 0], [99.0, 64.0, 0.0], Some([49.0, 64.0, 0.0])));
        assert!(!r.is_threat([0, 64, 0], [100.0, 64.0, 0.0], Some([10.0, 64.0, 0.0])));
        assert!(!r.is_threat([0, 64, 0], [99.0, 64.0, 0.0], Some([50.0, 64.0, 0.0])));
        assert!(!r.is_threat([0, 64, 0], [1.0, 64.0, 0.0], None));
    }

    #[test]
    fn emits_away_from_the_threat_only_while_live() {
        let mut r = Radar::new(Settings::default());
        let pos = [0, 64, 0];

        let contacts = [missile([0.0, 64.0, -5.0], [0.0, 64.0, -20.0])];
        assert!(r.tick(pos, REQUIRED_WATTS, false, &contacts));
        assert_eq!(r.threats().len(), 1);
        assert!(r.emits(pos, true, Facing::South));
        assert!(!r.emits(pos, true, Facing::North));
        assert!(!r.emits(pos, false, Facing::South));
    }
}
