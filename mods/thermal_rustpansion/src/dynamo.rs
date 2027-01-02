//! Thermal Rustpansion dynamos as pure rules: fuel, coolant and reactant burn into RF. The caller
//! owns the fuel slot and the pipes: it passes each tick's classified slot item, sends the offered
//! RF out, then reports what the neighbour accepted with [`Dynamo::sent`].

use rekkit_core::energy::RfBuffer;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::machine::{AugmentError, EnergyConfig, Redstone};

/// `MAX_FLUID`: every dynamo tank holds 4000 mB (`TileDynamoBase` 43, `TileDynamoSteam` 32-33).
const TANK_MB: u32 = 4_000;
/// Millibuckets drained per fuel or coolant refill (`TileDynamoMagmatic#generate` 47).
const REFILL_MB: u32 = 50;
const STEAM_THRESHOLD_MB: u64 = 2_000;
/// RF of fuel one millibucket of steam costs (`TileDynamoSteam#generate` 93).
const STEAM_RF_PER_MB: u64 = 2;
/// RF of fuel lost per time check while idle (`TileDynamoSteam#attenuate` 76).
const IDLE_BURN_RF: i64 = 10;
const AUGMENT_SLOTS: usize = 4;
// Indexed by augment level 0..=3; level 0 is never read.
const EFFICIENCY_MOD: [u64; 4] = [0, 10, 25, 50];
const OUTPUT_MOD: [u64; 4] = [1, 2, 4, 8];
const OUTPUT_EFFICIENCY_MOD: [u64; 4] = [0, 15, 10, 5];

/// `coalRF` (`TileDynamoSteam` 37), config `Fuels.Steam` / `coal`.
pub const COAL_RF: u64 = 48_000;
/// `charcoalRF` (`TileDynamoSteam` 38).
pub const CHARCOAL_RF: u64 = 32_000;
/// `woodRF` (`TileDynamoSteam` 39): any block whose material is wood.
pub const WOOD_RF: u64 = 4_500;
/// `blockCoalRF = coalRF * 10` (`TileDynamoSteam` 273-285).
pub const BLOCK_COAL_RF: u64 = COAL_RF * 10;
/// `otherRF = woodRF / 3` (`TileDynamoSteam` 275): saplings and one special item.
pub const OTHER_RF: u64 = WOOD_RF / 3;
/// `redstoneRF` (`TileDynamoEnervation` 26), config `Fuels.Enervation` / `redstone`.
pub const REDSTONE_RF: u64 = 64_000;
/// `blockRedstoneRF = redstoneRF * 10` (`TileDynamoEnervation` 153-158).
pub const BLOCK_REDSTONE_RF: u64 = REDSTONE_RF * 10;

/// Steam items by 26.4.1 id. Look up with [`table_rf`]; the caller tries these first, then
/// `WOOD_RF` for wooden blocks, then `OTHER_RF` for saplings and the special item, then
/// [`burn_rf`] for any other burnable.
pub const STEAM_ITEMS: &[(&str, u64)] = &[
    ("minecraft:coal", COAL_RF),
    ("minecraft:charcoal", CHARCOAL_RF),
    ("minecraft:coal_block", BLOCK_COAL_RF),
];
/// Enervation items by 26.4.1 id. Containers with stored RF are classified by the caller.
pub const ENERVATION_ITEMS: &[(&str, u64)] = &[
    ("minecraft:redstone", REDSTONE_RF),
    ("minecraft:redstone_block", BLOCK_REDSTONE_RF),
];
/// Reactant items by 26.4.1 id (`TileDynamoReactant` 31-35).
pub const REACTANT_ITEMS: &[(&str, u64)] = &[
    ("minecraft:sugar", 16_000),
    ("minecraft:gunpowder", 160_000),
    ("minecraft:blaze_powder", 640_000),
    ("minecraft:ghast_tear", 1_600_000),
    ("minecraft:nether_star", 6_400_000),
];

/// RF of a burnable item that has no table entry: `burnTime * 10 * 3 / 2`, with `burn_ticks` the
/// vanilla furnace burn time (`TileDynamoSteam#getEnergyValue` 267).
pub fn burn_rf(burn_ticks: u32) -> u64 {
    u64::from(burn_ticks).saturating_mul(10).saturating_mul(3) / 2
}

// Fluid tables are keyed by bare fluid name, as `FluidStack::fluid_id` carries it (e.g. "lava").
// Values are what `addFuel` / `addCoolant` store: the config value per bucket divided by 20
// (`TileDynamoMagmatic#addFuel` 151), so one refill of 50 mB gives this many RF.
// One bucket (1000 mB) is 20 refills, so it gives the config value in RF.
// Steam's water has no value: the steam tank makes the energy.
const WATER_INPUT: &[(&str, u64)] = &[("water", 0)];
const MAGMATIC_FUELS: &[(&str, u64)] = &[("lava", 9_000), ("pyrotheum", 100_000)];
const COMPRESSION_FUELS: &[(&str, u64)] = &[
    ("coal", 50_000),
    ("biofuel", 25_000),
    ("bioethanol", 25_000),
    ("fuel", 75_000),
    ("oil", 7_500),
];
const REACTANT_FLUIDS: &[(&str, u64)] = &[
    ("redstone", 30_000),
    ("glowstone", 37_500),
    ("mobessence", 25_000),
    ("sewage", 600),
    ("sludge", 600),
    ("seedoil", 12_500),
    ("biomass", 22_500),
    ("creosote", 10_000),
];
const COOLANTS: &[(&str, u64)] = &[("water", 20_000), ("cryotheum", 200_000), ("ice", 100_000)];

/// A fluid's name without its mod: a saved tank and a pipe give `thermal_rustpansion:coal`.
fn bare(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// Value of `name` in a table, 0 when absent.
pub fn table_rf(table: &[(&str, u64)], name: &str) -> u64 {
    table
        .iter()
        .find(|(n, _)| *n == name || *n == bare(name))
        .map_or(0, |(_, v)| *v)
}

fn in_table(table: &[(&str, u64)], name: &str) -> bool {
    table.iter().any(|(n, _)| *n == name || *n == bare(name))
}

fn to_i(v: u64) -> i64 {
    i64::try_from(v).unwrap_or(i64::MAX)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DynamoKind {
    Steam,
    Magmatic,
    Compression,
    Reactant,
    Enervation,
}

/// One dynamo type's data row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    pub base_power: u64,
    pub light: u8,
    pub tanks: usize,
    /// Tank 0 accepts these fluids, valued in RF per 50 mB refill.
    pub input_fluids: &'static [(&'static str, u64)],
    /// Tank 1 accepts these, valued in RF per 50 mB refill (Compression only).
    pub coolants: &'static [(&'static str, u64)],
}

const STEAM: Spec = Spec {
    base_power: 80,
    light: 7,
    tanks: 2,
    input_fluids: WATER_INPUT,
    coolants: &[],
};
const MAGMATIC: Spec = Spec {
    base_power: 80,
    light: 14,
    tanks: 1,
    input_fluids: MAGMATIC_FUELS,
    coolants: &[],
};
const COMPRESSION: Spec = Spec {
    base_power: 80,
    light: 7,
    tanks: 2,
    input_fluids: COMPRESSION_FUELS,
    coolants: COOLANTS,
};
const REACTANT: Spec = Spec {
    base_power: 80,
    light: 7,
    tanks: 1,
    input_fluids: REACTANT_FLUIDS,
    coolants: &[],
};
const ENERVATION: Spec = Spec {
    base_power: 80,
    light: 7,
    tanks: 0,
    input_fluids: &[],
    coolants: &[],
};

impl DynamoKind {
    pub fn spec(self) -> &'static Spec {
        match self {
            Self::Steam => &STEAM,
            Self::Magmatic => &MAGMATIC,
            Self::Compression => &COMPRESSION,
            Self::Reactant => &REACTANT,
            Self::Enervation => &ENERVATION,
        }
    }
}

/// The energy config of a dynamo (`TileDynamoBase`'s own ramp, not the machine's).
fn energy_config(base_power: u64) -> EnergyConfig {
    let max_energy = base_power * 500;
    let max_power_level = max_energy * 9 / 10;
    EnergyConfig {
        max_energy,
        max_power: base_power,
        min_power: base_power / 10,
        max_power_level,
        min_power_level: max_energy / 10,
        energy_ramp: max_power_level.checked_div(base_power).unwrap_or(0),
    }
}

/// The fuel slot, classified by the caller from its item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotItem {
    Empty,
    /// A burnable or reactant item with its RF value; the item is used up.
    Used(u64),
    /// An energy container item with the RF it gives up; the item stays.
    Container(u64),
}

impl SlotItem {
    pub const fn value(self) -> u64 {
        match self {
            Self::Empty => 0,
            Self::Used(v) | Self::Container(v) => v,
        }
    }
}

/// What the caller must do to the slot item after a tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotUse {
    None,
    /// Remove the item.
    Consumed,
    /// Set the container's stored energy to 0 and keep it (`TileDynamoEnervation#generate` 52-56).
    Drained,
}

#[derive(Debug, Clone, Copy)]
pub struct DynamoInput {
    pub powered: bool,
    /// The original's `timeCheck`: idle fuel loss and water use happen on these ticks.
    pub time_check: bool,
    pub slot: SlotItem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamoOutput {
    /// RF the caller may send out the facing side; report the result with [`Dynamo::sent`].
    pub offer_rf: u64,
    pub slot: SlotUse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DynamoEffect {
    Efficiency,
    Output,
    CoilDuct,
    Throttle,
    RedstoneControl,
}

/// A dynamo augment. Its levels run 1..=3; a 0 level is ignored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DynamoAugment {
    pub effects: Vec<(DynamoEffect, u8)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dynamo {
    pub kind: DynamoKind,
    pub facing: Direction,
    pub redstone: Redstone,
    /// Stored RF; `max_extract_rf` is the output limit.
    pub energy: RfBuffer,
    /// Fuel, coolant and reactant remainders in RF. They may go negative: the next refill
    /// either adds to them or overwrites them, as the original does.
    pub fuel_rf: i64,
    pub coolant_rf: i64,
    pub reactant_rf: i64,
    /// Multiplier of the reactant fuel refill; 100 from the field's initial value (`TileDynamoReactant` 30).
    pub reactant_mod: u64,
    pub tanks: Vec<FluidTank>,
    pub active: bool,
    pub fuel_mod: u64,
    pub energy_mod: u64,
    pub augments: Vec<DynamoAugment>,
    pub throttle: bool,
    /// `DYNAMO_COIL_DUCT`: the facing side may also fill, drain and move items
    /// (`TileDynamoBase#canFill` 550-552, `TileDynamoEnervation#getAccessibleSlots` 135).
    pub coil_duct: bool,
    pub redstone_augment: bool,
}

impl Dynamo {
    /// A new dynamo facing up with the item default: redstone control disabled, no augments.
    pub fn new(kind: DynamoKind) -> Self {
        let spec = kind.spec();
        let cfg = energy_config(spec.base_power);
        Self {
            kind,
            facing: Direction::Up,
            redstone: Redstone::Disabled,
            // `new EnergyStorage(maxEnergy, maxPower * 2)` (`TileDynamoBase` 80). Its maxExtract
            // is not in the tree; `max_power` is UNSURE.
            energy: RfBuffer::new(cfg.max_energy, cfg.max_power * 2, cfg.max_power),
            fuel_rf: 0,
            coolant_rf: 0,
            reactant_rf: 0,
            reactant_mod: 100,
            tanks: (0..spec.tanks).map(|_| FluidTank::new(TANK_MB)).collect(),
            active: false,
            fuel_mod: 100,
            energy_mod: 1,
            augments: Vec::new(),
            throttle: false,
            coil_duct: false,
            redstone_augment: false,
        }
    }

    /// One server tick. Generation runs when redstone allows and the dynamo can burn.
    pub fn tick(&mut self, input: DynamoInput) -> DynamoOutput {
        let cfg = energy_config(self.kind.spec().base_power);
        if self.redstone.allows(input.powered) && self.can_generate(input.slot, &cfg) {
            self.active = true;
            let slot = self.generate(input, &cfg);
            DynamoOutput {
                offer_rf: self.energy.stored_rf.min(self.energy.max_extract_rf),
                slot,
            }
        } else {
            self.active = false;
            if input.time_check {
                self.attenuate(&cfg);
            }
            DynamoOutput {
                offer_rf: 0,
                slot: SlotUse::None,
            }
        }
    }

    /// The neighbour took `accepted_rf` of the last offer.
    pub fn sent(&mut self, accepted_rf: u64) {
        self.energy.extract(accepted_rf, false);
    }

    /// Fill a tank from a pipe, with `fluid.fluid_id` a bare fluid name such as `"lava"`. Only
    /// fluids in the tank's table are taken. Returns mB accepted.
    pub fn fill(&mut self, tank: usize, fluid: FluidStack) -> u32 {
        let spec = self.kind.spec();
        let table = if tank == 0 {
            spec.input_fluids
        } else {
            spec.coolants
        };
        if !in_table(table, &fluid.fluid_id) {
            return 0;
        }
        self.tanks.get_mut(tank).map_or(0, |t| t.fill(fluid, true))
    }

    /// Light level: the type's value while active, else 0.
    pub fn light(&self) -> u8 {
        if self.active {
            self.kind.spec().light
        } else {
            0
        }
    }

    /// Comparator level 0-15 (`getScaledEnergyStored(15)`).
    pub fn comparator(&self) -> u8 {
        scaled(&self.energy, 15)
    }

    /// `rotateBlock`: with a receiver beside the dynamo, turn to the first side (after the
    /// current one) that has one; with none beside it, step to the next face.
    pub fn rotate(&mut self, receiver_on: impl Fn(Direction) -> bool) -> bool {
        let start = self.facing as usize;
        let side = |i: usize| Direction::ALL[(start + i) % 6];
        if Direction::ALL.iter().any(|d| receiver_on(*d)) {
            match (1..6).map(side).find(|d| receiver_on(*d)) {
                Some(d) => {
                    self.facing = d;
                    true
                }
                None => false,
            }
        } else {
            self.facing = side(1);
            true
        }
    }

    /// Install an augment into a free slot, or say why not (`TileDynamoBase#installAugment`).
    pub fn install_augment(&mut self, aug: DynamoAugment) -> Result<(), AugmentError> {
        let effects: Vec<(DynamoEffect, u8)> = aug
            .effects
            .into_iter()
            .filter(|(_, level)| *level > 0)
            .collect();
        if effects.is_empty()
            || effects
                .iter()
                .any(|(_, l)| usize::from(*l) >= OUTPUT_MOD.len())
        {
            return Err(AugmentError::NoEffect);
        }
        let has = |e: DynamoEffect| effects.iter().any(|(x, _)| *x == e);
        // An augment with both effects is a conflict; the original has no separate error for it.
        if has(DynamoEffect::Efficiency) && has(DynamoEffect::Output) {
            return Err(AugmentError::NoEffect);
        }
        if self.augments.len() >= AUGMENT_SLOTS {
            return Err(AugmentError::SlotsFull);
        }
        for pair in &effects {
            if self.augments.iter().any(|a| a.effects.contains(pair)) {
                return Err(AugmentError::Duplicate);
            }
            if pair.0 == DynamoEffect::Throttle && !self.redstone_augment {
                return Err(AugmentError::ChainBroken);
            }
        }
        self.augments.push(DynamoAugment { effects });
        self.recompute();
        Ok(())
    }

    /// Takes out the last installed augment (so a level chain never breaks) and recomputes the
    /// rest. None when there is none.
    pub fn remove_last_augment(&mut self) -> Option<DynamoAugment> {
        let removed = self.augments.pop()?;
        self.recompute();
        Some(removed)
    }

    /// Sets the augment list an item kept (`set_placed_by`) and recomputes the effects from it.
    pub fn restore_augments(&mut self, augments: Vec<DynamoAugment>) {
        self.augments = augments;
        self.recompute();
    }

    /// Every effect from the base values and the installed augments; install and removal both end
    /// here, so they never differ.
    fn recompute(&mut self) {
        let max_power = energy_config(self.kind.spec().base_power).max_power;
        self.fuel_mod = 100;
        self.energy_mod = 1;
        self.energy.max_extract_rf = max_power;
        self.coil_duct = false;
        self.throttle = false;
        self.redstone_augment = false;
        for augment in &self.augments {
            for &(effect, level) in &augment.effects {
                let i = usize::from(level);
                match effect {
                    DynamoEffect::Efficiency => {
                        self.fuel_mod = self.fuel_mod.saturating_add(EFFICIENCY_MOD[i]);
                    }
                    DynamoEffect::Output => {
                        self.energy_mod = self.energy_mod.max(OUTPUT_MOD[i]);
                        let transfer = max_power.saturating_mul(2).saturating_mul(OUTPUT_MOD[i]);
                        self.energy.max_extract_rf = self.energy.max_extract_rf.max(transfer);
                        self.fuel_mod = self.fuel_mod.saturating_sub(OUTPUT_EFFICIENCY_MOD[i]);
                    }
                    DynamoEffect::CoilDuct => self.coil_duct = true,
                    DynamoEffect::Throttle => self.throttle = true,
                    DynamoEffect::RedstoneControl => self.redstone_augment = true,
                }
            }
        }
        if !self.redstone_augment {
            self.redstone = Redstone::Disabled;
        }
    }

    fn tank_mb(&self, tank: usize) -> u64 {
        self.tanks.get(tank).map_or(0, |t| u64::from(t.amount_mb()))
    }

    /// RF per 50 mB refill of the fluid in a tank (0 when empty or not a fuel).
    fn tank_refill_rf(&self, tank: usize) -> u64 {
        let spec = self.kind.spec();
        let table = if tank == 0 {
            spec.input_fluids
        } else {
            spec.coolants
        };
        self.tanks
            .get(tank)
            .and_then(|t| t.fluid_id())
            .map_or(0, |id| table_rf(table, id))
    }

    fn drain_tank(&mut self, tank: usize, amount: u64) {
        if let Some(t) = self.tanks.get_mut(tank) {
            t.drain(u32::try_from(amount).unwrap_or(u32::MAX), true);
        }
    }

    /// `modifyEnergyStored`: adds a signed amount, clamped to 0..=capacity.
    fn modify_energy(&mut self, delta: i64) {
        let next = i128::from(self.energy.stored_rf) + i128::from(delta);
        let clamped = next.clamp(0, i128::from(self.energy.capacity_rf));
        self.energy.stored_rf = u64::try_from(clamped).unwrap_or(0);
    }

    /// `calcEnergy` (or `calcEnergyAugment` with the throttle): RF per tick before the output mod.
    /// The buffer's fill throttles it: low stored gives the most, a full buffer gives none.
    fn calc_energy(&self, c: &EnergyConfig) -> u64 {
        let stored = self.energy.stored_rf;
        let ramp_room = c.max_energy.saturating_sub(stored);
        if self.throttle {
            if stored >= c.max_energy {
                0
            } else if stored < c.min_power_level {
                c.max_power
            } else if stored >= c.max_energy.saturating_sub(c.energy_ramp) {
                1
            } else {
                ramp_room.checked_div(c.energy_ramp).unwrap_or(0)
            }
        } else if stored < c.min_power_level {
            c.max_power
        } else if stored > c.max_power_level {
            c.min_power
        } else {
            ramp_room.checked_div(c.energy_ramp).unwrap_or(0)
        }
    }

    fn can_generate(&self, slot: SlotItem, cfg: &EnergyConfig) -> bool {
        let has_slot = slot.value() > 0;
        let fuel = self.fuel_rf > 0;
        let tank0 = self.tank_mb(0);
        let tank1 = self.tank_mb(1);
        let refill = u64::from(REFILL_MB);
        match self.kind {
            DynamoKind::Steam => {
                if tank1 > STEAM_THRESHOLD_MB {
                    true
                } else if tank0 < cfg.max_power {
                    false
                } else {
                    fuel || has_slot
                }
            }
            DynamoKind::Magmatic => fuel || tank0 >= refill,
            DynamoKind::Compression => {
                if fuel {
                    self.coolant_rf > 0 || tank1 >= refill
                } else if self.coolant_rf > 0 {
                    tank0 >= refill
                } else {
                    tank0 >= refill && tank1 >= refill
                }
            }
            DynamoKind::Reactant => {
                if fuel {
                    self.reactant_rf > 0 || has_slot
                } else if self.reactant_rf > 0 {
                    tank0 >= refill
                } else {
                    tank0 >= refill && has_slot
                }
            }
            DynamoKind::Enervation => fuel || has_slot,
        }
    }

    fn generate(&mut self, input: DynamoInput, cfg: &EnergyConfig) -> SlotUse {
        if self.kind == DynamoKind::Steam {
            return self.generate_steam(input, cfg);
        }
        let calc = self.calc_energy(cfg);
        let mut slot = SlotUse::None;
        let fuel_mod = self.fuel_mod;
        let refill = u64::from(REFILL_MB);
        match self.kind {
            DynamoKind::Steam => {}
            DynamoKind::Magmatic => {
                if self.fuel_rf <= 0 {
                    let add = self.tank_refill_rf(0).saturating_mul(fuel_mod) / 100;
                    self.fuel_rf = self.fuel_rf.saturating_add(to_i(add));
                    self.drain_tank(0, refill);
                }
            }
            DynamoKind::Compression => {
                if self.fuel_rf <= 0 {
                    self.fuel_rf = to_i(self.tank_refill_rf(0).saturating_mul(fuel_mod) / 100);
                    self.drain_tank(0, refill);
                }
                if self.coolant_rf <= 0 {
                    self.coolant_rf = to_i(self.tank_refill_rf(1).saturating_mul(fuel_mod) / 100);
                    self.drain_tank(1, refill);
                }
            }
            DynamoKind::Reactant => {
                if self.fuel_rf <= 0 {
                    let per_fuel = self.tank_refill_rf(0).saturating_mul(self.reactant_mod) / 100;
                    self.fuel_rf = to_i(per_fuel.saturating_mul(fuel_mod) / 100);
                    self.drain_tank(0, refill);
                }
                if self.reactant_rf <= 0 {
                    if let SlotItem::Used(v) = input.slot {
                        let add = (v / 100).saturating_mul(fuel_mod);
                        self.reactant_rf = self.reactant_rf.saturating_add(to_i(add));
                        self.reactant_mod = 100;
                        slot = SlotUse::Consumed;
                    }
                }
            }
            DynamoKind::Enervation => {
                if self.fuel_rf <= 0 {
                    match input.slot {
                        SlotItem::Container(stored) => {
                            self.fuel_rf = self.fuel_rf.saturating_add(to_i(stored));
                            slot = SlotUse::Drained;
                        }
                        SlotItem::Used(v) => {
                            let add = v.saturating_mul(fuel_mod) / 100;
                            self.fuel_rf = self.fuel_rf.saturating_add(to_i(add));
                            slot = SlotUse::Consumed;
                        }
                        SlotItem::Empty => {}
                    }
                }
                let burn = to_i(calc.saturating_mul(self.energy_mod)).min(self.fuel_rf);
                self.modify_energy(burn);
                self.fuel_rf = self.fuel_rf.saturating_sub(burn);
                return slot;
            }
        }
        let burn = to_i(calc.saturating_mul(self.energy_mod));
        self.modify_energy(burn);
        self.fuel_rf = self.fuel_rf.saturating_sub(burn);
        if self.kind == DynamoKind::Compression {
            self.coolant_rf = self.coolant_rf.saturating_sub(burn);
        }
        if self.kind == DynamoKind::Reactant {
            self.reactant_rf = self.reactant_rf.saturating_sub(burn);
        }
        slot
    }

    /// `TileDynamoSteam#generate`: water becomes steam (2 RF per mB of fuel); steam burns to RF.
    fn generate_steam(&mut self, input: DynamoInput, cfg: &EnergyConfig) -> SlotUse {
        let steam_amount = cfg.max_power / 2;
        let calc = self.calc_energy(cfg);
        let energy_mod = self.energy_mod;
        let mut slot = SlotUse::None;
        if self.tank_mb(1) >= STEAM_THRESHOLD_MB + steam_amount * energy_mod {
            let gain = to_i(calc.saturating_mul(energy_mod));
            self.modify_energy(gain);
            self.drain_tank(1, (gain / 2).max(0) as u64);
            if self.fuel_rf > 0 {
                self.make_steam(input.time_check, steam_amount);
            }
        } else {
            if self.fuel_rf <= 0 {
                if let SlotItem::Used(v) = input.slot {
                    let add = v.saturating_mul(self.fuel_mod) / 100;
                    self.fuel_rf = self.fuel_rf.saturating_add(to_i(add));
                    slot = SlotUse::Consumed;
                }
            }
            if self.fuel_rf > 0 {
                self.make_steam(input.time_check, steam_amount);
            }
            let steam = self.tank_mb(1);
            if steam > STEAM_THRESHOLD_MB {
                let gain = to_i(
                    steam
                        .saturating_sub(STEAM_THRESHOLD_MB)
                        .saturating_mul(2)
                        .min(calc)
                        .saturating_mul(energy_mod),
                );
                self.modify_energy(gain);
                self.drain_tank(1, (gain / 2).max(0) as u64);
            }
        }
        slot
    }

    /// Fill the steam tank with `amount` mB and charge fuel for it; water drains on time checks.
    fn make_steam(&mut self, time_check: bool, amount: u64) {
        let steam = FluidStack::new("steam", u32::try_from(amount).unwrap_or(u32::MAX));
        let filled = self.tanks.get_mut(1).map_or(0, |t| t.fill(steam, true));
        let used = to_i(u64::from(filled).saturating_mul(STEAM_RF_PER_MB));
        self.fuel_rf = self.fuel_rf.saturating_sub(used);
        if time_check {
            self.drain_tank(0, u64::from(filled));
        }
    }

    fn attenuate(&mut self, cfg: &EnergyConfig) {
        self.fuel_rf = self.fuel_rf.saturating_sub(IDLE_BURN_RF).max(0);
        if self.kind == DynamoKind::Steam {
            self.drain_tank(1, cfg.min_power);
        }
    }
}

/// `value * scale / capacity`, clamped to `scale`; 0 for an empty capacity.
fn scaled(buffer: &RfBuffer, scale: u128) -> u8 {
    let level = u128::from(buffer.stored_rf)
        .saturating_mul(scale)
        .checked_div(u128::from(buffer.capacity_rf))
        .unwrap_or(0)
        .min(scale);
    u8::try_from(level).unwrap_or(0)
}
