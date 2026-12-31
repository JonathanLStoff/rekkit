//! Engines: fuel burn and power output rules (`TileEngine`, its subclasses and `TileGenerator`).

use rekkit_core::fluid::{FluidStack, FluidTank};
use serde::{Deserialize, Serialize};

pub const RF_PER_MJ: i32 = 10;
/// The most one push moves: `EnergyManager`'s 2000 times the demand modifier 1.5.
pub const TRANSFER: i32 = 3000;
/// The biogas engine's fuel and heating tanks and the generator's tank.
pub const TANK_MB: u32 = 10_000;
pub const GENERATOR_STORE_EU: f64 = 30_000.0;
const EU_PER_CYCLE: f64 = 5.0;
const RF_PER_CYCLE: i32 = 20;
const ASH_PER_ITEM: i32 = 7500;

const BIOMASS: &str = "forestry:fluid_biomass";
const ETHANOL: &str = "forestry:fluid_ethanol";
const LAVA: &str = "minecraft:lava";
pub const BIOGAS_FUELS: [&str; 6] = [
    BIOMASS,
    "minecraft:water",
    "forestry:fluid_milk",
    "forestry:fluid_seed_oil",
    "forestry:fluid_honey",
    "forestry:fluid_juice",
];
pub const GENERATOR_FUELS: [&str; 2] = [ETHANOL, BIOMASS];
pub const PEATS: [&str; 2] = ["forestry:peat", "forestry:bituminous_peat"];

/// RF a tick and ticks of burn.
fn peat_fuel(item: &str) -> Option<(i32, i32)> {
    match item {
        "forestry:peat" => Some((10, 5000)),
        "forestry:bituminous_peat" => Some((20, 6000)),
        _ => None,
    }
}

/// RF a tick, ticks a bucket burns, and how much faster it lets the engine cool.
fn biogas_fuel(fluid: &str) -> Option<(i32, u32, i32)> {
    match fluid {
        BIOMASS => Some((50, 1875, 1)),
        "minecraft:water" => Some((10, 1000, 3)),
        "forestry:fluid_milk" => Some((10, 10_000, 3)),
        "forestry:fluid_seed_oil" => Some((30, 2500, 1)),
        "forestry:fluid_honey" => Some((20, 2500, 1)),
        "forestry:fluid_juice" => Some((10, 2500, 1)),
        _ => None,
    }
}

/// EU a tick and ticks a millibucket lasts.
fn generator_fuel(fluid: &str) -> Option<(f64, i32)> {
    match fluid {
        ETHANOL => Some((24.0, 4)),
        BIOMASS => Some((6.0, 1)),
        _ => None,
    }
}

/// What one push brings a receiver with room for `room_mj` that takes at least `min_mj`.
pub fn offer(rf: i32, min_mj: f64, room_mj: f64) -> i32 {
    let room = (room_mj * f64::from(RF_PER_MJ) + 1e-6) as i32;
    let push = rf.min(TRANSFER).min(room).max(0);
    if f64::from(push) < min_mj * f64::from(RF_PER_MJ) {
        0
    } else {
        push
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Peat,
    Biogas,
    Clockwork,
    Electric,
    Generator,
}

impl Kind {
    fn max_heat(self) -> i32 {
        match self {
            Kind::Clockwork => 300_000,
            Kind::Electric => 3000,
            _ => 10_000,
        }
    }

    /// The RF store.
    pub fn capacity(self) -> i32 {
        match self {
            Kind::Peat => 300_000,
            Kind::Biogas => 450_000,
            Kind::Clockwork => 15_000,
            Kind::Electric => 150_000,
            Kind::Generator => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Cool,
    WarmedUp,
    Operating,
    RunningHot,
    Overheating,
    Melting,
}

impl Stage {
    fn of(level: f64) -> Self {
        match level {
            l if l < 0.20 => Stage::Cool,
            l if l < 0.45 => Stage::WarmedUp,
            l if l < 0.65 => Stage::Operating,
            l if l < 0.85 => Stage::RunningHot,
            l if l < 1.0 => Stage::Overheating,
            _ => Stage::Melting,
        }
    }

    /// The `stage` block state.
    pub fn name(self) -> &'static str {
        match self {
            Stage::Cool => "low",
            Stage::WarmedUp => "medium",
            Stage::Operating => "high",
            Stage::RunningHot => "higher",
            Stage::Overheating | Stage::Melting => "highest",
        }
    }

    fn piston_speed(self) -> f32 {
        match self {
            Stage::Cool => 0.03,
            Stage::WarmedUp => 0.04,
            Stage::Operating => 0.05,
            Stage::RunningHot => 0.06,
            Stage::Overheating => 0.07,
            Stage::Melting => 0.08,
        }
    }
}

/// What the peat engine's burn did to its inventory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PeatBurn {
    /// One fuel item left the input slot.
    pub ate: bool,
    /// One ash is due.
    pub ash: bool,
}

/// An engine's saved state; its items, tanks and RF are kept by the engine.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub heat: i32,
    /// The peat engine's ticks left, and those the fuel started with. The biogas engine keeps
    /// its burn tank's size in `burn_total`.
    pub burn: i32,
    pub burn_total: i32,
    pub fuel: String,
    pub ash: i32,
    pub tension: f32,
    pub delay: i32,
    pub active: bool,
    pub stroke: f32,
    pub stage_piston: u8,
    pub cooldown: bool,
    pub shutdown: bool,
    pub eu: f64,
    /// Ticks an active piston engine still waits for room; the generator's ticks towards
    /// its next millibucket.
    pub countdown: i32,
    /// The electrical engine's circuit board; its block keeps it beside this.
    #[serde(skip)]
    pub board: Option<crate::circuits::Board>,
}

impl State {
    /// (EU in, RF out) of a tick of the electrical engine with its circuits.
    fn electric(&self) -> (f64, i32) {
        let (eu, rf) = self.board.as_ref().map_or((0, 0), |board| board.electric());
        (EU_PER_CYCLE + f64::from(eu), RF_PER_CYCLE + rf)
    }

    /// The EU the electrical engine stores: that of two ticks.
    pub fn electric_store(&self) -> f64 {
        self.electric().0 * 2.0
    }

    fn heat_level(&self, kind: Kind) -> f64 {
        f64::from(self.heat) / f64::from(kind.max_heat())
    }

    pub fn stage(&self, kind: Kind) -> Stage {
        if kind != Kind::Clockwork {
            return Stage::of(self.heat_level(kind));
        }
        // Whole steps of 10000 heat, and it never melts.
        match Stage::of(f64::from(self.heat / 10_000) / 8.0) {
            Stage::Melting => Stage::Overheating,
            stage => stage,
        }
    }

    pub fn piston_speed(&self, kind: Kind) -> f32 {
        match kind {
            Kind::Clockwork if self.delay > 0 => 0.0,
            Kind::Clockwork => self.tension.round() / 100.0,
            _ => self.stage(kind).piston_speed(),
        }
    }

    pub fn may_burn(&self, kind: Kind) -> bool {
        kind == Kind::Clockwork || !self.cooldown
    }

    fn burning(&self, kind: Kind, burn_tank: &FluidTank) -> bool {
        self.may_burn(kind)
            && match kind {
                Kind::Peat => self.burn > 0,
                Kind::Biogas => burn_tank.amount_mb() > 0,
                Kind::Clockwork => self.tension > 0.0,
                Kind::Electric => self.eu >= self.electric().0,
                Kind::Generator => false,
            }
    }

    /// The RF a tick it makes now, for its screen (`getCurrentOutput`).
    pub fn output(&self, kind: Kind, redstone: bool, burn_tank: &FluidTank) -> i32 {
        if !redstone || !self.burning(kind, burn_tank) {
            return 0;
        }
        match kind {
            Kind::Peat => peat_fuel(&self.fuel).map_or(0, |fuel| fuel.0),
            Kind::Biogas => {
                let fuel = burn_tank.fluid_id().and_then(biogas_fuel);
                fuel.map_or(0, |fuel| fuel.0)
            }
            Kind::Electric => self.electric().1,
            Kind::Clockwork | Kind::Generator => 0,
        }
    }

    /// An engine that melted rests until it is cold.
    pub fn check_cooldown(&mut self, kind: Kind) {
        if self.stage(kind) == Stage::Melting && self.heat > 0 {
            self.cooldown = true;
        } else if self.cooldown && self.heat <= 0 {
            self.cooldown = false;
        }
    }

    /// The piston's part of a tick. `receiver` is whether what it faces takes energy at all, and
    /// then whether it would take some now. True on the ticks that push.
    pub fn stroke(&mut self, kind: Kind, redstone: bool, receiver: Option<bool>) -> bool {
        if self.stage_piston != 0 {
            self.stroke += self.piston_speed(kind);
            if self.stroke > 0.25 && self.stage_piston == 1 {
                self.stage_piston = 2;
            } else if self.stroke >= 0.5 {
                self.stroke = 0.0;
                self.stage_piston = 0;
            }
            return true;
        }
        match receiver.filter(|_| redstone) {
            Some(true) => {
                self.stage_piston = 1;
                self.active = true;
                self.countdown = 20;
            }
            Some(false) if self.active => {
                self.countdown -= 1;
                self.active = self.countdown > 0;
            }
            Some(false) => {}
            None => self.active = false,
        }
        false
    }

    /// `dissipateHeat` then `generateHeat`. `tanks` are the biogas engine's fuel, heating and
    /// burn tanks.
    pub fn change_heat(&mut self, kind: Kind, rf: i32, redstone: bool, tanks: &[FluidTank; 3]) {
        let burning = self.burning(kind, &tanks[2]);
        let hot = matches!(self.stage(kind), Stage::Operating | Stage::Overheating);
        if self.heat > 0 {
            self.heat -= match kind {
                Kind::Peat => i32::from(!burning) + i32::from(hot),
                Kind::Electric => i32::from(!burning || !redstone) + i32::from(hot),
                Kind::Biogas => {
                    let loss = 1 + i32::from(!burning) + i32::from(self.heat_level(kind) > 0.55);
                    loss * tanks[0]
                        .fluid_id()
                        .and_then(biogas_fuel)
                        .map_or(1, |fuel| fuel.2)
                }
                Kind::Clockwork | Kind::Generator => 0,
            };
        }
        let half_full = i64::from(rf) * 2 > i64::from(kind.capacity());
        match kind {
            Kind::Peat | Kind::Electric => {
                if burning && (redstone || kind == Kind::Peat) {
                    self.heat = (self.heat + 1 + i32::from(half_full)).min(kind.max_heat());
                }
            }
            // Not clamped to the most heat, unlike the others.
            Kind::Biogas if redstone && tanks[2].amount_mb() > 0 => {
                self.heat += match self.heat_level(kind) {
                    l if l >= 0.75 => 3,
                    l if l > 0.24 => 2,
                    l if l > 0.2 => 1,
                    _ => 0,
                };
            }
            _ => {}
        }
    }

    /// `fuel` is what is in the input slot, `waste_free` whether ash has somewhere to go.
    pub fn burn_peat(
        &mut self,
        rf: &mut i32,
        redstone: bool,
        fuel: Option<&str>,
        waste_free: bool,
    ) -> PeatBurn {
        let mut done = PeatBurn::default();
        if self.burn > 0 {
            self.burn -= 1;
            self.ash += 1;
            if self.ash >= ASH_PER_ITEM {
                self.ash = 0;
                done.ash = true;
            }
            if redstone && let Some((output, _)) = peat_fuel(&self.fuel) {
                *rf = (*rf + output).min(Kind::Peat.capacity());
            }
        } else if redstone
            && waste_free
            && let Some(fuel) = fuel
            && let Some((_, ticks)) = peat_fuel(fuel)
        {
            self.burn = ticks;
            self.burn_total = ticks;
            self.fuel = fuel.to_string();
            done.ate = true;
        }
        done
    }

    pub fn burn_biogas(&mut self, rf: &mut i32, redstone: bool, tanks: &mut [FluidTank; 3]) {
        let [fuel, heating, burn] = tanks;
        if !redstone || (fuel.amount_mb() < 1000 && burn.amount_mb() == 0) {
            return;
        }
        let level = self.heat_level(Kind::Biogas);
        if level > 0.25 && self.shutdown {
            self.shutdown = false;
        } else if self.shutdown && heating.fluid_id() == Some(LAVA) {
            self.heat = (self.heat + 20).min(Kind::Biogas.max_heat());
            heating.drain(1, true);
        }
        if level <= 0.2 {
            self.shutdown = true;
        } else if let Some(drained) = burn.drain(1, true) {
            let output = biogas_fuel(&drained.fluid_id).map_or(0, |fuel| fuel.0);
            *rf = (*rf + output).min(Kind::Biogas.capacity());
        } else if let Some(drained) = fuel.drain(1000, true)
            && let Some((_, ticks, _)) = biogas_fuel(&drained.fluid_id)
        {
            self.burn_total = ticks as i32;
            burn.contents = Some(FluidStack::new(drained.fluid_id, ticks));
        }
    }

    pub fn unwind(&mut self, rf: &mut i32) {
        self.heat = (self.tension * 10_000.0) as i32;
        if self.delay > 0 {
            self.delay -= 1;
        } else if self.tension > 0.0 {
            self.tension = if self.tension > 0.01 {
                self.tension * 0.9995
            } else {
                0.0
            };
            *rf = (*rf + 2 * self.tension as i32).min(Kind::Clockwork.capacity());
        }
    }

    /// One winding by hand; none when it is fully wound, else whether it hurts the winder.
    pub fn wind(&mut self) -> Option<bool> {
        if self.tension <= 0.0 {
            self.tension = 0.5;
        } else if self.tension < 8.5 {
            self.tension += (8.5 - self.tension) / 8.5 * 0.5;
        } else {
            return None;
        }
        let hurts = self.tension > 8.05;
        self.tension = self.tension.min(8.5);
        self.delay = 10;
        Some(hurts)
    }

    pub fn burn_electric(&mut self, rf: &mut i32, redstone: bool) {
        let (eu, made) = self.electric();
        if redstone && self.eu >= eu {
            self.eu -= eu;
            *rf = (*rf + made).min(Kind::Electric.capacity());
        }
    }

    /// A tick of the bio generator: EU into its store while all of a tick's output fits.
    pub fn generate(&mut self, tank: &mut FluidTank) {
        let Some((eu, rate)) = tank.fluid_id().and_then(generator_fuel) else {
            return;
        };
        if GENERATOR_STORE_EU - self.eu < eu {
            return;
        }
        self.eu += eu;
        self.countdown += 1;
        if self.countdown >= rate {
            self.countdown = 0;
            tank.drain(1, true);
        }
    }
}

/// What a client draws the piston from. It runs whole strokes of its own while the engine is
/// active and finishes the last one (`TileEngine.updateClientSide`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shown {
    since: i64,
    progress: f32,
    speed: f32,
    active: bool,
}

impl Shown {
    /// The piston's place in its stroke, 0 to 1.
    pub fn at(&self, now: f64) -> f32 {
        let progress = self.progress + (now - self.since as f64).max(0.0) as f32 * self.speed;
        if self.active {
            progress.fract()
        } else if self.progress > 0.0 && progress < 1.0 {
            progress
        } else {
            0.0
        }
    }

    pub fn update(&mut self, now: i64, speed: f32, active: bool) {
        if speed != self.speed || active != self.active {
            *self = Shown {
                since: now,
                progress: self.at(now as f64),
                speed,
                active,
            };
        }
    }
}
