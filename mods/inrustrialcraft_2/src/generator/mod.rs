//! IC2's generators (`TileEntityBaseGenerator` and its four sub-classes) without the engine.
//! The hook reads the world into `Around` when `looks` says so, answers the `Work` calls and
//! sends `Done::offer` to the net, then calls `sent` with what the net took.

mod kinds;

pub use kinds::{sun_visible, Wind};

use serde::{Deserialize, Serialize};

/// The charge slot (`SlotCharge` at index 0).
pub const CHARGE_SLOT: u32 = 0;
/// The fuel slot (index 1), on the two-slot generators.
pub const FUEL_SLOT: u32 = 1;
/// `tier = 1`: the tier of the charge slot and of `ElectricItem.charge`.
pub const TIER: i32 = 1;
/// `maxLava` of the geothermal generator.
pub const MAX_LAVA: i32 = 24000;
/// `maxWater` of the water mill (the fuel cap).
pub const MAX_WATER: i32 = 2000;

/// The five generator blocks (`BlockGenerator` metadata 0 to 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Generator,
    Geothermal,
    WaterMill,
    SolarPanel,
    WindMill,
}

impl Kind {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "inrustrialcraft_2:generator" => Some(Self::Generator),
            "inrustrialcraft_2:geothermal_generator" => Some(Self::Geothermal),
            "inrustrialcraft_2:water_mill" => Some(Self::WaterMill),
            "inrustrialcraft_2:solar_panel" => Some(Self::SolarPanel),
            "inrustrialcraft_2:wind_mill" => Some(Self::WindMill),
            _ => None,
        }
    }

    /// The constructor's `production` at the config defaults (EU per tick).
    pub const fn production(self) -> i32 {
        match self {
            Self::Generator => 10,
            Self::Geothermal => 20,
            Self::WaterMill => 2,
            Self::SolarPanel => 1,
            Self::WindMill => 4,
        }
    }

    /// `maxStorage` (the geothermal generator's is `max(energyGeo, 32)`).
    pub const fn capacity(self) -> i32 {
        match self {
            Self::Generator => 4000,
            Self::Geothermal => 32,
            Self::WaterMill => 2,
            Self::SolarPanel => 1,
            Self::WindMill => 4,
        }
    }

    /// `ContainerBaseGenerator`: two slots for the fuel burners, one for solar and wind.
    pub const fn slots(self) -> u32 {
        match self {
            Self::Generator | Self::Geothermal | Self::WaterMill => 2,
            Self::SolarPanel | Self::WindMill => 1,
        }
    }

    /// Whether `gainFuel` ever reads the fuel slot (Solar and Wind never do).
    pub const fn burns(self) -> bool {
        matches!(self, Self::Generator | Self::Geothermal | Self::WaterMill)
    }

    /// `delayActiveUpdate`: the activity meter decides, not every tick.
    pub const fn delays_active(self) -> bool {
        matches!(self, Self::WaterMill | Self::SolarPanel | Self::WindMill)
    }
}

/// What the hook read from the world for this tick (only on the ticks `looks` names).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Around {
    /// Water blocks in the 3x3x3 cube around the water mill (`updateWaterCount`).
    pub water_blocks: i32,
    /// `isSunVisible` of the block above a solar panel (see `sun_visible`).
    pub sun_visible: bool,
    /// The mill's y.
    pub height: i32,
    /// Non-air blocks in the wind box, the mill excluded (`updateObscuratedBlockCount`).
    pub obscured: i32,
    /// `world.N()`: rain.
    pub raining: bool,
    /// `world.M()`: thunder.
    pub thundering: bool,
    /// `IC2.windStrength`.
    pub wind_strength: i32,
}

/// The result of a fuel slot: the fuel it gave and, for the water mill, the production it sets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fuel {
    /// Fuel added (0 when the item is refused or the slot is empty).
    pub amount: i32,
    /// The water mill's production for this fuel (1 for a bucket, 2 for a cell); `None` keeps it.
    pub rate: Option<i32>,
}

/// The world side of a tick: the slots and the random source.
pub trait Work {
    /// `gainFuel`'s slot side: takes the fuel slot's item when it burns, and reports it.
    fn burn(&mut self) -> Fuel;
    /// `ElectricItem.charge` on the charge slot: how much the slot took, 0 when empty or not electric.
    fn charge(&mut self, available: i32, tier: i32) -> i32;
    /// A random number under `n`.
    fn below(&mut self, n: u32) -> u32;
}

/// What one tick changed, for the hook to act on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {
    /// `setActive` changed `active`.
    pub active_changed: bool,
    /// The wind mill broke: the hook sets the block to the plain generator and drops `sticks`.
    pub broke: bool,
    /// Sticks dropped when the wind mill breaks.
    pub sticks: u32,
    /// Energy offered to the net this tick (`min(production, storage)`).
    pub offer: i32,
}

/// The state of one generator. The original saves `fuel` and `energy` alone; the hooks read all of
/// it back for every tick.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Generator {
    /// `fuel`: ticks of burn left (lava units for the geothermal generator).
    pub fuel: i32,
    /// `storage`: the EU held.
    pub energy: i32,
    /// Whether the block shows as active.
    pub active: bool,
    /// The tick counter.
    ticker: i32,
    /// The production set by the fuel or the flow or the wind (`None`: the kind's constant).
    rate: Option<i32>,
    /// `substorage` of the wind mill.
    carry: f64,
    /// `subproduction` of the wind mill.
    subproduction: f64,
    /// `water`: the water count, scaled by the config percent.
    water: i32,
    /// `microStorage`: hundredths of EU of the water mill.
    micro: i32,
    /// `sunIsVisible`.
    sun: bool,
    /// `obscuratedBlockCount` of the wind mill.
    obscured: i32,
    /// `activityMeter`.
    meter: i32,
    /// `ticksSinceLastActiveUpdate`.
    since: i32,
}

impl Generator {
    /// Whether the next `tick` reads `Around`.
    pub fn looks(&self, kind: Kind) -> bool {
        match kind {
            Kind::SolarPanel | Kind::WindMill => self.ticker % 128 == 0,
            Kind::WaterMill => self.ticker % 128 == 0 && self.fuel <= 0,
            Kind::Generator | Kind::Geothermal => false,
        }
    }

    /// Whether the next wind-mill tick needs `Around::obscured` (`ticker % 1024`).
    pub fn counts_obscured(&self) -> bool {
        self.ticker % 1024 == 0
    }

    /// `g()`: one game tick, in IC2's order (fuel, energy, clamp, charge and offer, active).
    pub fn tick(&mut self, kind: Kind, around: &Around, work: &mut dyn Work) -> Done {
        let now = self.ticker;
        self.ticker = now.wrapping_add(1);
        let mut done = Done::default();

        // 1. gainFuel, when needsFuel; the water mill flows when no fuel is left.
        if kind.burns() && self.needs_fuel(kind) {
            let room = kind != Kind::Geothermal || self.fuel <= MAX_LAVA - 1000;
            let fuel = if room { work.burn() } else { Fuel::default() };
            if fuel.amount > 0 {
                self.fuel += fuel.amount;
                self.rate = fuel.rate.or(self.rate);
            } else if kind == Kind::WaterMill && self.fuel <= 0 {
                let production = self.flow_power(now, around);
                self.rate = Some(production);
                if production > 0 {
                    self.fuel += 1;
                }
            }
        }

        // 2. gainEnergy.
        let new_active = match kind {
            Kind::SolarPanel => self.solar_gain(now, around),
            Kind::WindMill => self.wind_gain(now, around, work, &mut done),
            Kind::Generator | Kind::Geothermal | Kind::WaterMill => self.base_gain(kind),
        };

        // 3. Clamp to the capacity.
        let capacity = kind.capacity();
        if self.energy > capacity {
            self.energy = capacity;
        }

        // 4. Charge the slot, then offer min(production, storage) to the net.
        if self.energy > 0 {
            let used = work.charge(self.energy, TIER);
            self.energy -= used;
            let output = self.production(kind).min(self.energy);
            if output > 0 {
                done.offer = output;
            }
        }

        // 5. setActive: every tick, or from the activity meter every 256 ticks.
        let changed = if kind.delays_active() {
            self.meter += if new_active { 1 } else { -1 };
            self.since = self.since.wrapping_add(1);
            if self.since % 256 == 0 {
                let active = self.meter > 0;
                self.meter = 0;
                Some(active)
            } else {
                None
            }
        } else {
            Some(new_active)
        };
        if let Some(active) = changed {
            done.active_changed = active != self.active;
            self.active = active;
        }
        done
    }

    /// `energy -= consumed`: the net took `consumed` of the offer (`sendEnergy`).
    pub fn sent(&mut self, consumed: i32) {
        self.energy -= consumed;
    }

    /// `sunIsVisible`, for the solar panel's screen.
    pub const fn sun(&self) -> bool {
        self.sun
    }

    /// `subproduction`, for the wind mill's gauges.
    pub const fn wind_power(&self) -> f64 {
        self.subproduction
    }

    /// `production`: the rate the fuel, flow or wind set, else the kind's constant.
    fn production(&self, kind: Kind) -> i32 {
        self.rate.unwrap_or(kind.production())
    }

    /// `needsFuel()` for each kind.
    fn needs_fuel(&self, kind: Kind) -> bool {
        match kind {
            Kind::Generator => {
                self.fuel <= 0 && self.energy + self.production(kind) <= kind.capacity()
            }
            Kind::Geothermal => self.fuel <= MAX_LAVA,
            Kind::WaterMill => self.fuel <= MAX_WATER,
            Kind::SolarPanel | Kind::WindMill => true,
        }
    }

    /// The base `gainEnergy`: one production while fuel burns and the storage has room.
    fn base_gain(&mut self, kind: Kind) -> bool {
        let production = self.production(kind);
        if self.fuel > 0 && self.energy + production <= kind.capacity() {
            self.energy += production;
            self.fuel -= 1;
            true
        } else {
            false
        }
    }
}
