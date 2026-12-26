//! The two furnaces that are not ElectricMachines: the Iron Furnace (vanilla fuel, no EU) and the
//! Induction Furnace (heat from EU, two smelting pairs).

use std::ops::Range;

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::energy::Buffer;

/// What one tick changed, for the hook.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {
    /// The active state after the tick (`getActive()`).
    pub active: bool,
    /// Whether the active state changed (`setActive` sends an update).
    pub active_changed: bool,
    /// Whether `d()` must run (`needsInvUpdate`).
    pub inventory_changed: bool,
}

/// Iron Furnace: `TileEntityIronFurnace#g` is a 160-tick smelt, fuel burns down every tick.
pub const IRON_OPERATION_TICKS: i32 = 160;
pub const IRON_INPUT: usize = 0;
pub const IRON_FUEL: usize = 1;
pub const IRON_OUTPUT: usize = 2;
pub const IRON_SLOTS: usize = 3;

/// The slots `side` reaches (`getStartInventorySide` and `getSizeInventorySide`).
pub fn iron_side_slots(side: Direction) -> Range<usize> {
    match side {
        Direction::Up => IRON_INPUT..IRON_FUEL,
        Direction::Down => IRON_FUEL..IRON_OUTPUT,
        _ => IRON_OUTPUT..IRON_SLOTS,
    }
}

/// The saved state of one Iron Furnace. Energy: none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct IronFurnace {
    /// Ticks of burn left (`fuel`).
    pub fuel: i32,
    /// Ticks the last fuel item gave (`maxFuel`).
    pub max_fuel: i32,
    /// Ticks of smelting done (`progress`).
    pub progress: i32,
    /// `getActive()`: changes only when burning changes.
    pub active: bool,
}

/// What the hook does with the Iron Furnace's slots and the vanilla smelting recipes.
pub trait IronFurnaceWork {
    /// `getFuelValueFor(slot 1)`: burn ticks of the fuel in slot 1, 0 when there is none.
    fn fuel_ticks(&self) -> i32;
    /// Consumes one fuel item from slot 1 (a container item replaces it, else count -1).
    fn take_fuel(&mut self);
    /// `canOperate()`: slot 0 smelts into slot 2 with room.
    fn can_operate(&self) -> bool;
    /// `operate()`: smelts slot 0 into slot 2 and consumes one input.
    fn operate(&mut self);
}

impl IronFurnace {
    /// `isBurning()`.
    pub fn is_burning(&self) -> bool {
        self.fuel > 0
    }

    /// `TileEntityIronFurnace#g`, in the Java's order.
    pub fn tick(&mut self, work: &mut dyn IronFurnaceWork) -> Done {
        let was_burning = self.is_burning();
        let mut inventory_changed = false;
        if self.fuel <= 0 && work.can_operate() {
            self.fuel = work.fuel_ticks();
            self.max_fuel = self.fuel;
            if self.fuel > 0 {
                work.take_fuel();
                inventory_changed = true;
            }
        }
        if self.is_burning() && work.can_operate() {
            self.progress += 1;
            if self.progress >= IRON_OPERATION_TICKS {
                self.progress = 0;
                work.operate();
                inventory_changed = true;
            }
        } else {
            self.progress = 0;
        }
        if self.fuel > 0 {
            self.fuel -= 1;
        }
        let active_changed = was_burning != self.is_burning();
        if active_changed {
            self.active = self.is_burning();
            inventory_changed = true;
        }
        Done {
            active: self.active,
            active_changed,
            inventory_changed,
        }
    }

    /// `gaugeProgressScaled(width)`: `progress * width / 160`.
    pub fn progress_scaled(&self, width: i32) -> i32 {
        self.progress * width / IRON_OPERATION_TICKS
    }

    /// `gaugeFuelScaled(width)`. A zero `max_fuel` takes the fuel left, or 160 when there is none.
    pub fn fuel_scaled(&mut self, width: i32) -> i32 {
        if self.max_fuel == 0 {
            self.max_fuel = self.fuel;
        }
        if self.max_fuel == 0 {
            self.max_fuel = IRON_OPERATION_TICKS;
        }
        self.fuel * width / self.max_fuel
    }
}

/// Induction Furnace: `TileEntityInduction`. EU buffer (`maxEnergy`, ctor 10000).
pub const INDUCTION_CAPACITY: i32 = 10_000;
pub const INDUCTION_MAX_INPUT: i32 = 128;
pub const INDUCTION_TIER: i32 = 2;
/// The heat ceiling (`maxHeat`).
pub const MAX_HEAT: i32 = 10_000;
/// Progress to finish one smelt (`progress >= 4000`).
pub const INDUCTION_PROGRESS_DONE: i32 = 4_000;
/// EU spent per tick while smelting.
pub const INDUCTION_PROGRESS_ENERGY: i32 = 15;
pub const INDUCTION_INPUT_A: usize = 0;
pub const INDUCTION_INPUT_B: usize = 1;
pub const INDUCTION_FUEL: usize = 2;
pub const INDUCTION_OUTPUT_A: usize = 3;
pub const INDUCTION_OUTPUT_B: usize = 4;
pub const INDUCTION_SLOTS: usize = 5;

/// The slots `side` reaches on an Induction Furnace.
pub fn induction_side_slots(side: Direction) -> Range<usize> {
    match side {
        Direction::Down => INDUCTION_FUEL..INDUCTION_OUTPUT_A,
        Direction::Up => INDUCTION_INPUT_A..INDUCTION_FUEL,
        _ => INDUCTION_OUTPUT_A..INDUCTION_SLOTS,
    }
}

/// The saved state of one Induction Furnace. Energy lives in the caller's `Buffer`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InductionFurnace {
    /// Heat, 0 to `MAX_HEAT` (`heat`).
    pub heat: i32,
    /// Progress towards `INDUCTION_PROGRESS_DONE` (`progress`).
    pub progress: i32,
    /// `getActive()`.
    pub active: bool,
}

/// What the hook does with the Induction Furnace's charge slot and its two smelting pairs.
pub trait InductionWork {
    /// `provideEnergy()` from the charge slot (slot 2): adds EU up to `room` and returns what it
    /// added. Batteries add their whole charge, unclamped.
    fn refill(&mut self, room: i32, tier: i32) -> i32;
    /// `canOperate()`: either pair (0 to 3, 1 to 4) can run.
    fn can_operate(&self) -> bool;
    /// `operate()`: runs pair 0 to 3, then pair 1 to 4, each only when it can.
    fn operate(&mut self);
}

impl InductionFurnace {
    /// `TileEntityInduction#g`, in the Java's order. `powered` is the redstone state.
    pub fn tick(
        &mut self,
        buffer: &mut Buffer,
        powered: bool,
        work: &mut dyn InductionWork,
    ) -> Done {
        let mut inventory_changed = false;
        if buffer.energy <= buffer.capacity {
            let added = work.refill(buffer.demand(), INDUCTION_TIER);
            buffer.energy += added;
            inventory_changed = added > 0;
        }
        let mut new_active = self.active;
        if self.heat == 0 {
            new_active = false;
        }
        if self.progress >= INDUCTION_PROGRESS_DONE {
            work.operate();
            inventory_changed = true;
            self.progress = 0;
            new_active = false;
        }
        let can = work.can_operate();
        if buffer.energy > 0 && (can || powered) {
            buffer.energy -= 1;
            self.heat = (self.heat + 1).min(MAX_HEAT);
            new_active = true;
        } else {
            self.heat -= self.heat.min(4);
        }
        if new_active && self.progress != 0 {
            if !can || buffer.energy < INDUCTION_PROGRESS_ENERGY {
                if !can {
                    self.progress = 0;
                }
                new_active = false;
            }
        } else if can {
            // Stays off when the buffer cannot pay for a smelt tick (keeps `energy` from going negative).
            new_active = buffer.energy >= INDUCTION_PROGRESS_ENERGY;
        } else {
            self.progress = 0;
        }
        if new_active && can {
            self.progress += self.heat / 30;
            buffer.energy -= INDUCTION_PROGRESS_ENERGY;
        }
        let active_changed = new_active != self.active;
        self.active = new_active;
        Done {
            active: new_active,
            active_changed,
            inventory_changed,
        }
    }

    /// `getHeat()`: heat as a whole percent.
    pub fn heat_percent(&self) -> i32 {
        self.heat * 100 / MAX_HEAT
    }

    /// `gaugeProgressScaled(width)`: `progress * width / 4000`.
    pub fn progress_scaled(&self, width: i32) -> i32 {
        self.progress * width / INDUCTION_PROGRESS_DONE
    }
}
