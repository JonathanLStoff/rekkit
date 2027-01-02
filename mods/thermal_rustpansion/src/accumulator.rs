//! Thermal Rustpansion 4.1.5's aqueous accumulator without the engine (`TileAccumulator`): a water
//! generator into one tank locked to water. Rate, tank, sides and redstone follow `TileAccumulator`
//! and `TileMachineBase`; the hooks read the water sources, rain and biome around the block.

use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::machine::{Augment, AugmentError, Effect, Flags, Redstone, Tier, AUGMENT_SLOTS};

const WATER: &str = "minecraft:water";
/// `TileAccumulator.genRate`: mB per check, times the speed augment's `processMod`.
const GEN_RATE_MB: u32 = 800;
/// `FluidTankAdv(4000)` in `TileAccumulator`, scaled by `TileMachineBase.FLUID_CAPACITY` per tier.
const TANK_MB: u32 = 4000;
const FLUID_CAPACITY: [u32; 4] = [1, 2, 4, 8];
/// `transferOutputFluid` offers at most this much per check.
const OUTPUT_MB: u32 = 500;
/// `TEAugments.MACHINE_SPEED_PROCESS_MOD`, indexed by augment level.
const SPEED_PROCESS_MOD: [u32; 4] = [1, 2, 4, 8];
const MAX_AUGMENT_LEVEL: u8 = 3;
/// Side states: 0 none, 1 fluid out. Every side starts at 1.
const SIDE_STATES: usize = 2;
const SIDE_FLUID_OUT: usize = 1;

/// What the hooks read around the block for one tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Surroundings {
    /// Water source blocks (metadata 0) on the six faces, 0..=6.
    pub water_sources: u8,
    /// It is raining and the block can see the sky.
    pub rain_on_top: bool,
    /// The biome is the Nether's: the accumulator does not start there.
    pub in_nether: bool,
}

/// What one `tick` changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Change {
    /// mB the tank accepted this tick.
    pub filled_mb: u32,
    pub started: bool,
    pub stopped: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Accumulator {
    tier: Tier,
    pub tank: FluidTank,
    pub sides: [usize; 6],
    pub flags: Flags,
    pub redstone: Redstone,
    pub augments: Vec<Augment>,
    process_mod: u32,
    speed_level: u8,
    active: bool,
}

impl Accumulator {
    /// A new accumulator with its config defaults installed (`BlockMachine#initialize`).
    pub fn new(tier: Tier) -> Self {
        let mut accumulator = Self {
            tier,
            tank: FluidTank::new(TANK_MB * FLUID_CAPACITY[tier.index()]),
            sides: [1; 6],
            flags: Flags::default(),
            redstone: Redstone::default(),
            augments: Vec::new(),
            process_mod: 1,
            speed_level: 0,
            active: false,
        };
        for augment in crate::augment::machine_defaults() {
            // A new accumulator has every slot free and no duplicate: the defaults always fit.
            let _ = accumulator.install_augment(augment);
        }
        accumulator
    }

    /// Installs an augment of the kinds an accumulator has (speed, auto output, reconfig sides,
    /// redstone control); the rest are refused.
    pub fn install_augment(&mut self, augment: Augment) -> Result<(), AugmentError> {
        if self.augments.contains(&augment) {
            return Err(AugmentError::Duplicate);
        }
        if self.augments.len() >= AUGMENT_SLOTS[self.tier.index()] {
            return Err(AugmentError::SlotsFull);
        }
        let mut applies = false;
        for &(effect, level) in &augment.effects {
            match effect {
                Effect::MachineSpeed => self.check_speed(level)?,
                Effect::AutoOutput | Effect::ReconfigSides | Effect::RedstoneControl => {}
                _ => continue,
            }
            applies = true;
        }
        if !applies {
            return Err(AugmentError::NoEffect);
        }
        self.augments.push(augment);
        self.recompute();
        Ok(())
    }

    pub const fn tier(&self) -> Tier {
        self.tier
    }

    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Tank size in mB (`onLevelChange`).
    pub fn capacity_mb(&self) -> u32 {
        self.tank.capacity_mb
    }

    /// mB added per timeCheck while it runs: `genRate` times `processMod`.
    pub fn rate_mb(&self) -> u32 {
        GEN_RATE_MB * self.process_mod
    }

    /// Whether the side's state gives fluid out (state 1).
    pub fn gives_fluid(&self, dir: Direction) -> bool {
        self.sides[dir as usize] == SIDE_FLUID_OUT
    }

    /// Rejects a state the block does not have.
    pub fn set_side(&mut self, dir: Direction, state: usize) -> bool {
        if state < SIDE_STATES {
            self.sides[dir as usize] = state;
            true
        } else {
            false
        }
    }

    pub fn cycle_side(&mut self, dir: Direction) -> usize {
        let next = (self.sides[dir as usize] + 1) % SIDE_STATES;
        self.sides[dir as usize] = next;
        next
    }

    /// `transferOutputFluid`: the water the hook offers to the sides in state 1, when the auto
    /// output augment is in. The hook then calls `output_taken` with what a side accepted.
    pub fn output_offer(&self) -> Option<FluidStack> {
        if !self.flags.auto_output {
            return None;
        }
        let fluid = self.tank.fluid_id()?;
        Some(FluidStack::new(fluid, self.tank.amount_mb().min(OUTPUT_MB)))
    }

    pub fn output_taken(&mut self, moved_mb: u32) {
        self.tank.drain(moved_mb, true);
    }

    /// `fill`/`canFill` delegate to the tank, which is locked to water.
    pub fn fill(&mut self, fluid: FluidStack, do_fill: bool) -> u32 {
        if fluid.fluid_id != WATER {
            return 0;
        }
        self.tank.fill(fluid, do_fill)
    }

    /// `drain`: from the tank, on any side (the tank is the only fluid store).
    pub fn drain(&mut self, max_mb: u32, do_drain: bool) -> Option<FluidStack> {
        self.tank.drain(max_mb, do_drain)
    }

    /// Machine speed augment: `processMod` for levels 1..=3, in order and at most the tier.
    fn check_speed(&self, level: u8) -> Result<(), AugmentError> {
        if level == 0 || level > MAX_AUGMENT_LEVEL {
            return Err(AugmentError::NoEffect);
        }
        if usize::from(level) > self.tier.index() {
            return Err(AugmentError::TierTooLow);
        }
        if level <= self.speed_level {
            return Err(AugmentError::Duplicate);
        }
        if level != self.speed_level + 1 {
            return Err(AugmentError::ChainBroken);
        }
        Ok(())
    }

    /// Takes out the last installed augment (so a level chain never breaks) and recomputes the
    /// rest. None when there is none.
    pub fn remove_last_augment(&mut self) -> Option<Augment> {
        let removed = self.augments.pop()?;
        self.recompute();
        Some(removed)
    }

    /// Every effect from the base values and the installed augments; install and removal both end
    /// here, so they never differ.
    fn recompute(&mut self) {
        self.speed_level = 0;
        self.process_mod = 1;
        self.flags = Flags::default();
        for augment in &self.augments {
            for &(effect, level) in &augment.effects {
                if level == 0 {
                    continue;
                }
                let level = level.min(MAX_AUGMENT_LEVEL);
                match effect {
                    Effect::MachineSpeed => {
                        self.speed_level = self.speed_level.max(level);
                        self.process_mod =
                            self.process_mod.max(SPEED_PROCESS_MOD[usize::from(level)]);
                    }
                    Effect::AutoOutput => self.flags.auto_output = true,
                    Effect::ReconfigSides => self.flags.reconfig_sides = true,
                    Effect::RedstoneControl => self.flags.redstone_control = true,
                    _ => {}
                }
            }
        }
    }

    /// One server tick. `time_check` is the original's `timeCheck`: the only moment the tank fills.
    /// Passive generation (`passiveGen`) is off in 4.1.5, so it has no branch here.
    pub fn tick(&mut self, powered: bool, time_check: bool, around: Surroundings) -> Change {
        let runs = self.redstone.allows(powered);
        let mut change = Change::default();
        if self.active {
            if time_check && (around.water_sources >= 2 || around.rain_on_top) {
                change.filled_mb = self.tank.fill(FluidStack::new(WATER, self.rate_mb()), true);
            }
            if !runs {
                self.active = false;
                change.stopped = true;
            }
        } else if runs && !around.in_nether {
            self.active = true;
            change.started = true;
        }
        change
    }
}
