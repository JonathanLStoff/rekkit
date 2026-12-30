//! The cyclic assembler's rules without the engine. The hooks read a schematic's 3x3 grid into
//! `Schematic`, call `plan` (which takes nothing), look the result up on `Craft::grid`, and call
//! `commit`, which takes ingredients and energy only when that result fits the output slot.

use crate::machine::{Redstone, Tier};
use rekkit_core::energy::RfBuffer;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::inventory::{Inventory, ItemStack};
use serde::{Deserialize, Serialize};

pub const SCHEMATIC: &str = "thermal_rustpansion:diagram_schematic";

pub const SCHEMATIC_SLOT: usize = 0;
pub const OUTPUT_SLOT: usize = 1;
/// Slot 2 is the charge slot; the original's ingredient search starts here too.
pub const CHARGE_SLOT: usize = 2;
pub const SLOT_COUNT: usize = 21;
pub const GRID: usize = 9;

/// Flat RF per craft (`TileAssembler.createItem`: needs 20 stored, takes 20).
pub const ENERGY_PER_CRAFT: u64 = 20;
pub const TANK_MB: u32 = 10_000;
/// `Machine.Assembler` default sides: bottom and top buffer input, four sides output.
pub const DEFAULT_SIDES: [usize; 6] = [1, 1, 2, 2, 2, 2];
/// Damage value that matches any damage in a recipe cell.
const WILDCARD_DAMAGE: u16 = 32_767;

const fn buffer_slots() -> [usize; 18] {
    let mut out = [0; 18];
    let mut i = 0;
    while i < 18 {
        out[i] = 3 + i;
        i += 1;
    }
    out
}

const fn every_slot() -> [usize; 20] {
    let mut out = [0; 20];
    out[1] = 1;
    let mut i = 0;
    while i < 18 {
        out[2 + i] = 3 + i;
        i += 1;
    }
    out
}

/// Slots 3 to 20: the buffer the ingredients come from.
static BUFFER_SLOTS: [usize; 18] = buffer_slots();
/// Slots 0, 1 and 3 to 20 (side state 5).
static EVERYTHING: [usize; 20] = every_slot();

/// One cell of a schematic's 3x3 grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ingredient {
    pub stack: ItemStack,
    /// Ore dictionary name the cell matches by (the schematic's `Ore<n>` tag), if any.
    pub ore: Option<String>,
    /// The fluid a filled container cell takes from the tank instead of an item.
    pub fluid: Option<FluidStack>,
}

/// A schematic's recipe: the nine cells from its `Slot0`..`Slot8` tags (`Ore0`..`Ore8` for
/// `ore`). Its result is not stored; the engine finds it from the grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schematic {
    pub cells: [Option<Ingredient>; GRID],
}

/// What the engine knows about items.
pub trait Lookup {
    /// Whether `stack` is in the ore dictionary entry `ore`.
    fn has_ore(&self, stack: &ItemStack, ore: &str) -> bool;
    /// The item left behind when `stack` is used up (a bucket), already dropped when broken.
    fn container(&self, stack: &ItemStack) -> Option<ItemStack>;
}

/// A craft that has picked its ingredients but not yet taken anything for good.
#[derive(Debug, Clone, PartialEq)]
pub struct Craft {
    /// The crafting grid the engine finds the result on. Each filled cell holds one item.
    pub grid: [Option<ItemStack>; GRID],
    inventory: Inventory,
    tank: FluidTank,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Assembler {
    pub energy: RfBuffer,
    pub inventory: Inventory,
    pub tank: FluidTank,
    pub sides: [usize; 6],
    /// Defaults for saves made before the field existed.
    #[serde(default)]
    pub redstone: Redstone,
    /// Defaults to basic for saves made before the field existed.
    #[serde(default = "basic_tier")]
    pub tier: Tier,
}

fn basic_tier() -> Tier {
    Tier::Basic
}

impl Assembler {
    pub fn new(energy: RfBuffer) -> Self {
        Self {
            energy,
            inventory: Inventory::new(SLOT_COUNT),
            tank: FluidTank::new(TANK_MB),
            sides: DEFAULT_SIDES,
            redstone: Redstone::default(),
            tier: Tier::Basic,
        }
    }

    /// Whether the output slot takes `result` whole.
    pub fn output_fits(&self, result: &ItemStack) -> bool {
        match &self.inventory.slots[OUTPUT_SLOT] {
            None => result.count <= result.max_stack_size,
            Some(out) => out.can_merge(result) && out.count + result.count <= result.max_stack_size,
        }
    }

    /// Picks the ingredients for `schematic` without taking anything. `output` is the schematic's
    /// own result, `None` when its grid makes no recipe. `runs` is the redstone check.
    /// No process time: the original crafts in one step on the server's check, and `commit` is
    /// that step.
    pub fn plan(
        &self,
        schematic: &Schematic,
        output: Option<&ItemStack>,
        lookup: &impl Lookup,
        runs: bool,
    ) -> Option<Craft> {
        let output = output?;
        let has_schematic = self.inventory.slots[SCHEMATIC_SLOT]
            .as_ref()
            .is_some_and(|s| s.item_id == SCHEMATIC);
        if !runs || !has_schematic || self.energy.stored_rf < ENERGY_PER_CRAFT {
            return None;
        }
        if !self.output_fits(output) {
            return None;
        }
        self.select(schematic, lookup)
    }

    /// Applies a planned craft once the engine has found its `result`. Nothing changes unless
    /// there is a result that fits and the energy is there, so no ingredient is used up without
    /// its result. Call it straight after `plan`, with no change in between.
    pub fn commit(&mut self, craft: Craft, result: Option<ItemStack>) -> bool {
        let Some(result) = result else {
            return false;
        };
        if self.energy.stored_rf < ENERGY_PER_CRAFT || !self.output_fits(&result) {
            return false;
        }
        self.inventory = craft.inventory;
        self.tank = craft.tank;
        self.inventory.insert_into_slots(result, &[OUTPUT_SLOT]);
        self.energy.stored_rf -= ENERGY_PER_CRAFT;
        true
    }

    fn select(&self, schematic: &Schematic, lookup: &impl Lookup) -> Option<Craft> {
        let mut inventory = self.inventory.clone();
        let mut tank = self.tank.clone();
        let mut grid: [Option<ItemStack>; GRID] = Default::default();

        for (cell, grid_cell) in schematic.cells.iter().zip(grid.iter_mut()) {
            let Some(cell) = cell else {
                continue;
            };
            let fluid_here = cell.fluid.as_ref().filter(|fluid| {
                tank.fluid_id() == Some(fluid.fluid_id.as_str())
                    && tank.amount_mb() >= fluid.amount_mb
            });
            if let Some(fluid) = fluid_here {
                tank.drain(fluid.amount_mb, true);
                *grid_cell = Some(cell.stack.clone());
                continue;
            }
            // Searches from the charge slot on, as the original does.
            let slot = (CHARGE_SLOT..inventory.len()).find(|&s| {
                inventory.slots[s]
                    .as_ref()
                    .is_some_and(|stack| matches_cell(stack, cell, lookup))
            })?;
            *grid_cell = Some(take_one(&mut inventory, slot, lookup)?);
        }

        Some(Craft {
            grid,
            inventory,
            tank,
        })
    }
}

fn matches_cell(stack: &ItemStack, cell: &Ingredient, lookup: &impl Lookup) -> bool {
    match &cell.ore {
        Some(ore) => lookup.has_ore(stack, ore),
        None => {
            stack.item_id == cell.stack.item_id
                && (cell.stack.damage == WILDCARD_DAMAGE || stack.damage == cell.stack.damage)
        }
    }
}

/// Takes one item from `slot`, returns it as a grid stack, and puts its container in the buffer.
/// Fails, changing nothing, when the container fits nowhere and the slot still has items.
fn take_one(inventory: &mut Inventory, slot: usize, lookup: &impl Lookup) -> Option<ItemStack> {
    let mut left = inventory.slots[slot].clone()?;
    let grid_stack = ItemStack {
        count: 1,
        ..left.clone()
    };
    left.count = left.count.saturating_sub(1);
    let remaining = (left.count > 0).then_some(left);

    let mut next = inventory.clone();
    next.slots[slot] = remaining.clone();
    if let Some(container) = lookup.container(&grid_stack) {
        let mut with_buffer = next.clone();
        if with_buffer
            .insert_into_slots(container.clone(), &BUFFER_SLOTS)
            .is_none()
        {
            next = with_buffer;
        } else if remaining.is_some() {
            return None;
        } else {
            next.slots[slot] = Some(container);
        }
    }
    *inventory = next;
    Some(grid_stack)
}

/// Whether side `state` lets items and fluid in (states 1, 3, 4, 5).
pub fn allows_insert(state: usize) -> bool {
    matches!(state, 1 | 3 | 4 | 5)
}

/// Whether side `state` lets items and fluid out (states 2, 5).
pub fn allows_extract(state: usize) -> bool {
    matches!(state, 2 | 5)
}

/// Whether side `state` takes an item into `slot` (states 1, 3, 4, 5).
pub fn may_insert(state: usize, slot: usize) -> bool {
    allows_insert(state) && side_slots(state).contains(&slot)
}

/// As `may_insert`, but slot 0 takes only a schematic.
pub fn may_insert_item(state: usize, slot: usize, item_id: &str) -> bool {
    may_insert(state, slot) && (slot != SCHEMATIC_SLOT || item_id == SCHEMATIC)
}

/// Whether side `state` takes an item out of `slot` (states 2, 5).
pub fn may_extract(state: usize, slot: usize) -> bool {
    allows_extract(state) && side_slots(state).contains(&slot)
}

fn side_slots(state: usize) -> &'static [usize] {
    match state {
        1 => &BUFFER_SLOTS,
        2 => &[OUTPUT_SLOT],
        3 => &BUFFER_SLOTS[..9],
        4 => &BUFFER_SLOTS[9..],
        5 => &EVERYTHING,
        _ => &[],
    }
}
