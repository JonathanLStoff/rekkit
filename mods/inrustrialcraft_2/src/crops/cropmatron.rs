//! The cropmatron (`TileEntityCropmatron`): its energy, gauge, scan box and the feed of
//! fertilizer, hydration and weed-ex into the crop it finds.

use super::plant::{Plant, Rng};
use serde::{Deserialize, Serialize};

/// `maxEnergy`.
pub const MAX_ENERGY: i32 = 1000;
/// `maxInput`: an offer above this explodes the machine.
pub const MAX_INPUT: i32 = 32;
/// EU per scan step, and per fertilizer, hydration or weed-ex action.
const SCAN_COST: i32 = 1;
const ACTION_COST: i32 = 10;

/// What the feed slots hold this step (the hook reads slots 0, 3 and 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Feed {
    /// A fertilizer item in slot 0.
    pub fertilizer: bool,
    /// Water left in the hydrating cell in slot 3; 0 for none.
    pub cell_water: i32,
    /// A weed-ex item in slot 6.
    pub weed_ex: bool,
}

/// What one step used: the hook removes a fertilizer, drains the cell, damages the weed-ex.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Step {
    pub fertilized: bool,
    pub hydrated: i32,
    pub weed_ex: bool,
}

/// The answer to an energy offer (`injectEnergy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inject {
    /// Offers above `MAX_INPUT` explode the machine; the caller gets 0 back.
    Explode,
    /// `returned` is what did not fit.
    Accepted { returned: i32 },
}

/// The cropmatron's saved state: energy and where the scan box is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Matron {
    pub energy: i32,
    pub scan_x: i32,
    pub scan_y: i32,
    pub scan_z: i32,
}

impl Default for Matron {
    fn default() -> Self {
        Self {
            energy: 0,
            scan_x: -4,
            scan_y: -1,
            scan_z: -4,
        }
    }
}

impl Matron {
    /// `injectEnergy`: taken up to the capacity, the rest comes back.
    pub fn inject(&mut self, offered: i32) -> Inject {
        if offered > MAX_INPUT {
            return Inject::Explode;
        }
        let taken = offered.min(MAX_ENERGY - self.energy).max(0);
        self.energy += taken;
        Inject::Accepted {
            returned: offered - taken,
        }
    }

    /// The gauge (`TileEntityCropmatron` gauge): `energy * width / 1000`, 0 when empty, capped at `width`.
    pub fn gauge(&self, width: i32) -> i32 {
        if self.energy <= 0 {
            0
        } else {
            (self.energy * width / MAX_ENERGY).min(width)
        }
    }

    /// `scan()` step 0: the box moves on (X fastest, then Z, then Y) and the offset to read is
    /// returned, for 1 EU. `None` without energy. X and Z start at -4, so the first offset is -3.
    pub fn advance(&mut self) -> Option<(i32, i32, i32)> {
        if self.energy < SCAN_COST {
            return None;
        }
        self.energy -= SCAN_COST;
        self.scan_x += 1;
        if self.scan_x > 4 {
            self.scan_x = -4;
            self.scan_z += 1;
            if self.scan_z > 4 {
                self.scan_z = -4;
                self.scan_y += 1;
                if self.scan_y > 1 {
                    self.scan_y = -1;
                }
            }
        }
        Some((self.scan_x, self.scan_y, self.scan_z))
    }

    /// The feed of a crop found by `advance`: fertilizer, then hydration, then weed-ex. Each
    /// costs 10 EU and only runs when the energy covers it (the gate is not read in the Java).
    pub fn feed(&mut self, plant: &mut Plant, feed: Feed, rng: Rng<'_>) -> Step {
        let mut step = Step::default();
        if feed.fertilizer && self.energy >= ACTION_COST && plant.apply_fertilizer(false) {
            self.energy -= ACTION_COST;
            step.fertilized = true;
        }
        if feed.cell_water > 0 && self.energy >= ACTION_COST {
            let water = plant.apply_hydration(false, feed.cell_water);
            if water > 0 {
                self.energy -= ACTION_COST;
                step.hydrated = water;
            }
        }
        if feed.weed_ex && self.energy >= ACTION_COST && plant.apply_weed_ex(false, rng) {
            self.energy -= ACTION_COST;
            step.weed_ex = true;
        }
        step
    }
}
