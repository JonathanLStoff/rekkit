//! RustyRails's boiler: the fire heats the firebox, the firebox boils water into steam, and a hot boiler
//! that is filled with water when its tank is empty blows up.

use serde::{Deserialize, Serialize};

/// `TileBoilerFirebox`: the heat a boiler starts at and never falls below.
pub const HEAT_START: f32 = 20.0;
/// Water boils into steam from this heat.
const STEAM_HEAT: f32 = 100.0;
/// Water filled into an empty tank at this heat or more explodes the boiler.
const EXPLODE_HEAT: f32 = 300.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// `width * width * height` tanks under the firebox.
    pub tanks: u32,
    pub high_pressure: bool,
}

impl Shape {
    pub fn max_heat(self) -> f32 {
        if self.high_pressure {
            1000.0
        } else {
            500.0
        }
    }

    fn ticks(self) -> u32 {
        if self.high_pressure {
            8
        } else {
            16
        }
    }

    fn steam_per_tank(self) -> f32 {
        if self.high_pressure {
            32.0
        } else {
            16.0
        }
    }

    pub fn water_capacity(self) -> f32 {
        self.tanks as f32 * 4000.0
    }

    pub fn steam_capacity(self) -> f32 {
        self.tanks as f32 * 1000.0 * self.steam_per_tank()
    }

    /// `TileBoiler#explode`: the explosion's strength.
    pub fn blast(self) -> f32 {
        5.0 + 0.1 * self.tanks as f32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fill {
    pub accepted: f32,
    pub explode: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick {
    pub burning: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Boiler {
    pub heat: f32,
    /// Fuel burn time left, in ticks.
    pub burn_time: f32,
    pub burning: bool,
    /// Ticks since the last conversion.
    pub cycle: u32,
    pub water: f32,
    pub steam: f32,
}

impl Default for Boiler {
    fn default() -> Self {
        Self {
            heat: HEAT_START,
            burn_time: 0.0,
            burning: false,
            cycle: 0,
            water: 0.0,
            steam: 0.0,
        }
    }
}

/// `TileBoilerFirebox#increaseHeat` and `#reduceHeat`: one tick of heat. The hotter the firebox, the less
/// each tick adds, and the faster it cools.
pub fn heat_step(heat: f32, max: f32, burning: bool, tanks: f32) -> f32 {
    let level = heat / max;
    let thresholds = [0.25, 0.5, 0.75];
    if burning {
        let k = thresholds.iter().filter(|&&t| level < t).count() as f32;
        (heat + (0.05 + 0.05 * k) / tanks).min(max)
    } else {
        let k = thresholds.iter().filter(|&&t| level > t).count() as f32;
        (heat - (0.05 + 0.05 * k) / tanks).max(HEAT_START)
    }
}

/// Water into a tank: an empty tank at 300 heat or more explodes and refuses it.
pub fn fill_water_tank(water: &mut f32, capacity: f32, heat: f32, mb: f32) -> Fill {
    if *water <= 0.0 && heat >= EXPLODE_HEAT && mb > 0.0 {
        return Fill {
            accepted: 0.0,
            explode: true,
        };
    }
    let accepted = mb.min(capacity - *water).max(0.0);
    *water += accepted;
    Fill {
        accepted,
        explode: false,
    }
}

impl Boiler {
    /// `TileBoilerFirebox#g`: one tick. `fuel` gives the burn time of the next fuel, or None when there is none.
    pub fn tick(&mut self, shape: Shape, fuel: &mut dyn FnMut() -> Option<f32>) -> Tick {
        self.heat = heat_step(
            self.heat,
            shape.max_heat(),
            self.burning,
            shape.tanks as f32,
        );
        self.cycle += 1;
        if self.cycle >= shape.ticks() {
            self.cycle = 0;
            self.convert(shape, fuel);
        }
        Tick {
            burning: self.burning,
        }
    }

    /// `#getFuelPerConversion`, `#addFuel` and the steam of one conversion.
    fn convert(&mut self, shape: Shape, fuel: &mut dyn FnMut() -> Option<f32>) {
        let tanks = shape.tanks as f32;
        let h = self.heat / shape.max_heat();
        let needed = (6.4 - 0.08 * tanks) * (9.0 - 8.0 * h) * tanks;
        while self.burn_time < needed {
            let Some(value) = fuel() else { break };
            self.burn_time += value;
        }
        self.burning = self.burn_time >= needed;
        if self.burning {
            self.burn_time -= needed;
        }
        if self.heat >= STEAM_HEAT {
            let drained = self.water.min(tanks);
            self.water -= drained;
            self.steam = (self.steam + 160.0 * drained).min(shape.steam_capacity());
        }
    }

    pub fn fill_water(&mut self, shape: Shape, mb: f32) -> Fill {
        fill_water_tank(&mut self.water, shape.water_capacity(), self.heat, mb)
    }

    /// Steam given to neighbours this tick: up to 80 mB, when the boiler is not hot or is at least half full.
    pub fn outflow(&mut self, shape: Shape) -> f32 {
        if self.steam > 0.0
            && (self.heat < STEAM_HEAT || self.steam >= shape.steam_capacity() / 2.0)
        {
            let out = self.steam.min(80.0);
            self.steam -= out;
            out
        } else {
            0.0
        }
    }
}
