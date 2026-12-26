//! Railcraft's steam engines: steam becomes energy, the piston's stroke hands it on, and the hobby engine
//! burns its own fuel and makes its own steam.

use serde::{Deserialize, Serialize};

use crate::boiler::{fill_water_tank, heat_step, Fill, HEAT_START};

/// Steam used per MJ at full output.
const STEAM_PER_MJ: f32 = 5.0;
/// The hobby engine's water tank.
const WATER_CAPACITY: f32 = 4000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Hobby,
    Low,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    /// MJ per tick at full steam.
    pub max_mj: f32,
    pub steam_cap: f32,
    pub max_energy: f32,
    /// Most MJ handed over in one stroke.
    pub max_extracted: f32,
}

impl Kind {
    pub fn stats(self) -> Stats {
        match self {
            Kind::Hobby => Stats {
                max_mj: 2.0,
                steam_cap: 4000.0,
                max_energy: 10000.0,
                max_extracted: 40.0,
            },
            Kind::Low => Stats {
                max_mj: 4.0,
                steam_cap: 8000.0,
                max_energy: 20000.0,
                max_extracted: 80.0,
            },
            Kind::High => Stats {
                max_mj: 8.0,
                steam_cap: 8000.0,
                max_energy: 30000.0,
                max_extracted: 160.0,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Blue,
    Green,
    Yellow,
    Orange,
    Red,
    Overheat,
}

/// What the stroke hands its energy to: the receiver's limits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sink {
    pub min: f32,
    pub max: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    pub stage: Stage,
    /// The piston's progress this tick.
    pub speed: f32,
    /// MJ handed over this tick, at the middle of the stroke.
    pub handed: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Engine {
    pub energy: f32,
    pub steam: f32,
    /// Steam taken towards the next MJ (`steamUsed`).
    pub steam_used: f32,
    /// Piston progress through the stroke, 0 to 1.
    pub stroke: f32,
    /// Moving average of the MJ made per tick (`currentOutput`).
    pub average: f32,
    /// Hobby only.
    pub heat: f32,
    pub burning: bool,
    pub burn_time: f32,
    pub cycle: u32,
    pub water: f32,
}

impl Engine {
    pub fn stage(&self, kind: Kind) -> Stage {
        let level = self.energy / kind.stats().max_energy;
        if level >= 1.0 {
            Stage::Overheat
        } else if level < 0.2 {
            Stage::Blue
        } else if level < 0.4 {
            Stage::Green
        } else if level < 0.6 {
            Stage::Yellow
        } else if level < 0.8 {
            Stage::Orange
        } else {
            Stage::Red
        }
    }

    /// `TileEngine#burn`, `TileEngineSteam#burn`. `sink` is the power receiver on the output side, and
    /// `fuel` gives the burn time of the next fuel for the hobby engine.
    pub fn tick(
        &mut self,
        kind: Kind,
        powered: bool,
        sink: Option<Sink>,
        fuel: &mut dyn FnMut() -> Option<f32>,
    ) -> Tick {
        let s = kind.stats();
        let stage = self.stage(kind);
        if kind == Kind::Hobby {
            self.fire(s, stage != Stage::Overheat && powered, fuel);
        }

        let per_tick = s.max_mj * STEAM_PER_MJ;
        let mut output = 0.0;
        if stage == Stage::Overheat {
            self.energy = (self.energy - 5.0).max(0.0);
            self.vent();
        } else if powered {
            if self.steam >= s.steam_cap / 2.0 - 160.0 {
                self.draw(per_tick - 1.0);
            }
            self.draw(1.0);
            if self.steam_used >= per_tick {
                self.steam_used -= per_tick;
                self.energy = (self.energy + s.max_mj).min(s.max_energy);
                output = s.max_mj;
            }
        } else {
            if self.energy > 1.0 {
                self.energy -= 1.0;
            }
            self.steam_used = 0.0;
            self.vent();
        }
        self.average = (self.average * 74.0 + output) / 75.0;

        let speed = (0.16 * self.energy / s.max_energy).max(0.01);
        let sending = sink.filter(|k| self.energy >= k.min);
        let mut handed = 0.0;
        if self.stroke > 0.0 || sending.is_some() {
            let before = self.stroke;
            self.stroke += speed;
            if let Some(k) = sending {
                if before < 0.5 && self.stroke >= 0.5 {
                    handed = k.max.min(s.max_extracted).min(self.energy);
                    self.energy -= handed;
                }
            }
            if self.stroke >= 1.0 {
                self.stroke = 0.0;
            }
        }

        Tick {
            stage,
            speed,
            handed,
        }
    }

    /// Steam from a pipe or tank. Refused unless powered.
    pub fn fill_steam(&mut self, kind: Kind, mb: f32, powered: bool) -> f32 {
        if !powered {
            return 0.0;
        }
        let accepted = mb.min(kind.stats().steam_cap - self.steam).max(0.0);
        self.steam += accepted;
        accepted
    }

    /// The hobby's water. Filling an empty tank at 300 heat or more explodes it (blast 2.0).
    pub fn fill_water(&mut self, mb: f32) -> Fill {
        fill_water_tank(&mut self.water, WATER_CAPACITY, self.heat, mb)
    }

    fn draw(&mut self, mb: f32) {
        let take = mb.min(self.steam).max(0.0);
        self.steam -= take;
        self.steam_used += take;
    }

    /// Steam lost to the air: 5 mB a tick.
    fn vent(&mut self) {
        self.steam = (self.steam - 5.0).max(0.0);
    }

    /// The hobby's fire: heat every tick, and every 20 ticks one conversion of fuel into burn time and water
    /// into steam.
    fn fire(&mut self, s: Stats, can_fuel: bool, fuel: &mut dyn FnMut() -> Option<f32>) {
        self.heat = heat_step(self.heat, 500.0, self.burning, 1.0).max(HEAT_START);
        self.cycle += 1;
        if self.cycle < 20 {
            return;
        }
        self.cycle = 0;
        let needed = (8.0 * (9.0 - 8.0 * self.heat / 500.0)).round();
        while can_fuel && self.burn_time < needed {
            let Some(value) = fuel() else { break };
            self.burn_time += value;
        }
        self.burning = self.burn_time >= needed;
        self.burn_time = (self.burn_time - needed).max(0.0);
        if self.heat >= 100.0 {
            let drained = self.water.min(1.0);
            self.water -= drained;
            self.steam = (self.steam + 160.0 * drained).min(s.steam_cap);
        }
    }
}
