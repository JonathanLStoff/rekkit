//! The Canning Machine (`TileEntityCanner`): cans food, fills fuel cans and jetpacks, presses CF packs.

use std::ops::Range;

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use super::furnaces::Done;
use crate::energy::Buffer;

/// EU buffer (`super(4, 1, 631, 32)`).
pub const CAPACITY: i32 = 631;
pub const MAX_INPUT: i32 = 32;
/// Never set in the Java: tier 0.
pub const TIER: i32 = 0;
/// EU per tick while progressing (`energyconsume`).
pub const ENERGY_PER_TICK: i32 = 1;
/// Ticks of a fuel operation (`operationLength`); the cap for fuel mode.
pub const OPERATION_TICKS: i32 = 600;
pub const INPUT_SLOT: usize = 0;
pub const CHARGE_SLOT: usize = 1;
pub const OUTPUT_SLOT: usize = 2;
pub const MODE_SLOT: usize = 3;
pub const SLOT_COUNT: usize = 4;

/// The mode the item in the mode slot selects (`getMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Empty or another item: no operation.
    None,
    /// Tin can: food canning.
    Food,
    /// Empty fuel can or jetpack: fuel.
    Fuel,
    /// CF pack: pellets.
    Pellets,
}

/// `getFoodValue`: half the hunger the food restores, rounded up.
pub fn food_cans(hunger: i32) -> i32 {
    (hunger.max(0) + 1) / 2
}

/// `getFoodMeta`: the kind of a filled can, for the food whose effect stays in it; 0 for the rest.
pub fn can_kind(food: &str) -> i32 {
    match food {
        "minecraft:rotten_flesh" => 1,
        "minecraft:spider_eye" | "minecraft:poisonous_potato" => 2,
        "minecraft:chicken" => 3,
        "minecraft:golden_apple" => 4,
        "minecraft:enchanted_golden_apple" => 5,
        _ => 0,
    }
}

/// `fuelValue` of a fuel item at the accumulated `quality` (`canner_fuels`); 0 for a non-fuel.
/// Redstone, glowstone and gunpowder scale with the quality so far, in whole units.
pub fn fuel_value(item: &str, quality: i32) -> i32 {
    match item {
        "inrustrialcraft_2:coalfuel_cell" => 2548,
        "inrustrialcraft_2:biofuel_cell" => 868,
        "minecraft:redstone" => quality * 2 / 10,
        "minecraft:glowstone_dust" => quality * 3 / 10,
        "minecraft:gunpowder" => quality * 4 / 10,
        _ => 0,
    }
}

/// `leftSide`: the side to the machine's left, from its facing number (2 west, 3 east, 4 south,
/// otherwise north).
pub fn left_side(facing: i32) -> Direction {
    match facing {
        2 => Direction::West,
        3 => Direction::East,
        4 => Direction::South,
        _ => Direction::North,
    }
}

/// The slots `side` reaches: the left side takes the charge, down the mode item, up the input,
/// the others the output.
pub fn canner_side_slots(side: Direction, left: Direction) -> Range<usize> {
    if side == left {
        CHARGE_SLOT..OUTPUT_SLOT
    } else {
        match side {
            Direction::Down => MODE_SLOT..SLOT_COUNT,
            Direction::Up => INPUT_SLOT..CHARGE_SLOT,
            _ => OUTPUT_SLOT..MODE_SLOT,
        }
    }
}

/// The saved state of one Canning Machine. Energy lives in the caller's `Buffer`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Canner {
    /// Ticks of the operation so far (`progress`).
    pub progress: i32,
    /// Fuel accumulated for the fuel mode (`fuelQuality`).
    pub fuel_quality: i32,
    /// `getActive()`.
    pub active: bool,
}

/// What the hook does with the Canning Machine's slots.
pub trait CannerWork {
    /// `getMode()`: from the item in slot 3.
    fn mode(&self) -> Mode;
    /// `food_cans` of slot 0's item (`food`); 0 when it is not food.
    fn food(&self) -> i32;
    /// `fuel_value` of slot 0's item at `quality`; 0 when it is not fuel.
    fn fuel(&self, quality: i32) -> i32;
    /// `canOperate()` for the current mode; `quality` is the fuel accumulated so far.
    fn can_operate(&self, quality: i32) -> bool;
    /// `operate(incremental)`: consumes one input. Food: `food` cans into slot 2, taken from slot
    /// 3. Fuel: the fuel can or jetpack from `quality` on the last step. Pellets: a pack's damage
    /// down by 2, moved to slot 2 when spent.
    fn operate(&mut self, mode: Mode, last: bool, quality: i32);
    /// `provideEnergy()` from the charge slot: adds EU up to `room`, returns what it added.
    fn refill(&mut self, room: i32, tier: i32) -> i32;
}

impl Canner {
    /// The progress gauge's length `l`: 50 per food can, 50 for pellets, else 600.
    pub fn progress_length(mode: Mode, food: i32) -> i32 {
        match mode {
            Mode::Food => 50 * food,
            Mode::Pellets => 50,
            _ => OPERATION_TICKS,
        }
    }

    /// `progress * width / l`; 0 when `l` is 0 (the Java would divide by zero).
    pub fn progress_scaled(&self, mode: Mode, food: i32, width: i32) -> i32 {
        let length = Self::progress_length(mode, food);
        if length <= 0 {
            0
        } else {
            self.progress * width / length
        }
    }

    /// `TileEntityCanner#g`, in the Java's order.
    pub fn tick(&mut self, buffer: &mut Buffer, work: &mut dyn CannerWork) -> Done {
        let mode = work.mode();
        let mut inventory_changed = false;
        let can = work.can_operate(self.fuel_quality);
        if buffer.energy <= ENERGY_PER_TICK * OPERATION_TICKS && can {
            let added = work.refill(buffer.demand(), TIER);
            buffer.energy += added;
            inventory_changed = added > 0;
        }
        let mut new_active = self.active;
        let triggered = can
            && match mode {
                Mode::Food => self.progress >= work.food() * 50,
                Mode::Fuel => self.progress > 0 && self.progress % 100 == 0,
                Mode::Pellets => self.progress >= 50,
                Mode::None => false,
            };
        if triggered {
            let last = mode != Mode::Fuel || self.progress >= OPERATION_TICKS;
            if mode == Mode::Fuel {
                self.fuel_quality += work.fuel(self.fuel_quality);
            }
            work.operate(mode, last, self.fuel_quality);
            if last {
                self.fuel_quality = 0;
                self.progress = 0;
                new_active = false;
            }
            inventory_changed = true;
        }
        if new_active && self.progress != 0 {
            if !can || buffer.energy < ENERGY_PER_TICK {
                if !can && mode != Mode::Fuel {
                    self.fuel_quality = 0;
                    self.progress = 0;
                }
                new_active = false;
            }
        } else if can {
            // Stays off when the buffer cannot pay for a tick (keeps `energy` from going negative).
            new_active = buffer.energy >= ENERGY_PER_TICK;
        } else if mode != Mode::Fuel {
            self.fuel_quality = 0;
            self.progress = 0;
        }
        if new_active {
            self.progress += 1;
            buffer.energy -= ENERGY_PER_TICK;
        }
        let active_changed = new_active != self.active;
        self.active = new_active;
        Done {
            active: new_active,
            active_changed,
            inventory_changed,
        }
    }

    /// `energy` gauge: 0 when empty, else `energy * 14 / 600`, capped at 14.
    pub fn energy_scaled(buffer: &Buffer) -> i32 {
        if buffer.energy <= 0 {
            0
        } else {
            (buffer.energy * 14 / (ENERGY_PER_TICK * OPERATION_TICKS)).min(14)
        }
    }
}
