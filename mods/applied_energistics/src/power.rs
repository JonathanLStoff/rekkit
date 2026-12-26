//! The power a network runs on (`TileController`, `TilePoweredBase`), in its own units.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Units in one MJ of BuildRust's.
pub const PER_MJ: f32 = 5.0;
/// Units in one EU of IndustrialCraft's.
pub const PER_EU: f32 = 2.0;
/// The controller itself, and sixteen cables.
const CONTROLLER: f32 = 6.0;
const CABLES: f32 = 16.0;
/// What the store holds beside what sixty ticks use.
const LEAST: f32 = 4000.0;
const TICKS: f32 = 60.0;
/// The use is measured over so many ticks.
const MEASURED: usize = 20;

/// What a network takes each tick.
pub fn drain(cables: usize, machines: f32) -> f32 {
    CONTROLLER + cables as f32 / CABLES + machines
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Power {
    pub stored: f32,
    #[serde(skip)]
    used: f32,
    #[serde(skip)]
    before: VecDeque<f32>,
}

impl Power {
    pub fn with(stored: f32) -> Self {
        Self {
            stored,
            ..Self::default()
        }
    }

    pub fn max(&self) -> f32 {
        self.average() * TICKS + LEAST
    }

    /// Units a tick, over the last second.
    pub fn average(&self) -> f32 {
        if self.before.is_empty() {
            return 0.0;
        }
        self.before.iter().sum::<f32>() / self.before.len() as f32
    }

    /// How much more it takes.
    pub fn wanted(&self) -> f32 {
        (self.max() - self.stored).max(0.0)
    }

    /// Adds units, and says how many were too many.
    pub fn add(&mut self, units: f32) -> f32 {
        let taken = units.min(self.wanted());
        self.stored += taken;
        units - taken
    }

    pub fn has(&self, units: f32) -> bool {
        self.stored >= units
    }

    pub fn take(&mut self, units: f32) -> bool {
        let enough = self.has(units);
        if enough {
            self.stored -= units;
            self.used += units;
        }
        enough
    }

    /// Pays one unit for each item, and says for how many it was enough.
    pub fn pay_for(&mut self, items: i64) -> i64 {
        let paid = items.min(self.stored as i64);
        if self.take(paid as f32) {
            paid
        } else {
            0
        }
    }

    /// Ends a tick of a network that takes `drain`; false: it is out of power.
    pub fn tick(&mut self, drain: f32) -> bool {
        self.before.push_back(std::mem::take(&mut self.used));
        if self.before.len() > MEASURED {
            self.before.pop_front();
        }
        let on = self.take(drain);
        if !on {
            self.stored = 0.0;
        }
        on
    }
}
