//! Thermal Rustpansion 4.1.5's phytogenic insolator without the engine (`TileInsolator`). Recipes are
//! `InsolatorManager#addDefaultRecipes`: each plant row registers a fertilizer recipe and a rich
//! fertilizer recipe (`addDefaultRecipe`). Slots, sides, the water tank, power and the tick follow
//! `TileInsolator` and `TileMachineBase`; the augments set speed and secondary chance.

use rekkit_core::energy::RfBuffer;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::inventory::{Inventory, ItemStack};
use rekkit_core::side::Direction;
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};

use crate::machine::{
    Augment, AugmentError, Effect, EnergyConfig, Flags, Recipe, Redstone, SecondaryOutput,
    SideState, Step, TickInput, Tier, AUGMENT_SLOTS, STORAGE_MOD,
};

const WATER: &str = "minecraft:water";
pub const FERTILIZER: &str = "thermal_rustpansion:fertilizer";
pub const RICH_FERTILIZER: &str = "thermal_rustpansion:rich_fertilizer";
/// `InsolatorManager.DEFAULT_ENERGY` and `DEFAULT_ENERGY_SPECIAL`.
const ENERGY: u64 = 7200;
const ENERGY_RICH: u64 = 9600;
/// `cropMultiplierSpecial`: rich fertilizer triples the primary output and the chance below 100.
const CROP_MULTIPLIER: u32 = 3;
/// `Machine.Insolator.BasePower` default.
const BASE_POWER: u64 = 20;
/// `FluidTankAdv(10000)` in `TileInsolator`, scaled by `TileMachineBase.FLUID_CAPACITY` per tier.
const TANK_MB: u32 = 10_000;
const FLUID_CAPACITY: [u32; 4] = [1, 2, 4, 8];
const ENERGY_TRANSFER: [u64; 4] = [3, 6, 12, 24];
const AUTO_TRANSFER: [u32; 4] = [8, 16, 32, 64];
/// `TEAugments` tables, indexed by augment level.
const SPEED_PROCESS_MOD: [u32; 4] = [1, 2, 4, 8];
const SPEED_ENERGY_MOD: [u32; 4] = [1, 3, 8, 20];
const SECONDARY_MOD: [u32; 4] = [0, 10, 15, 20];
const MAX_AUGMENT_LEVEL: u8 = 3;

const PLANT_SLOT: usize = 0;
const FERTILIZER_SLOT: usize = 1;
const PRIMARY_OUT: usize = 2;
const SECONDARY_OUT: usize = 3;
/// Slot 4 is the energy charge slot; the energy-item rule is not here.
const SLOT_COUNT: usize = 5;
const INSERT_SLOTS: &[usize] = &[PLANT_SLOT, FERTILIZER_SLOT];
const EXTRACT_SLOTS: &[usize] = &[PLANT_SLOT, FERTILIZER_SLOT, PRIMARY_OUT, SECONDARY_OUT];
const DIRECT: [usize; 2] = [PLANT_SLOT, FERTILIZER_SLOT];
const REVERSED: [usize; 2] = [FERTILIZER_SLOT, PLANT_SLOT];

const NONE: SideState = SideState {
    slots: &[],
    insert: false,
    extract: false,
};

/// Side states as the `sideCache` index, from `TileInsolator#initialize`'s slot groups.
const SIDES: [SideState; 8] = [
    NONE,
    SideState {
        slots: &[PLANT_SLOT, FERTILIZER_SLOT],
        insert: true,
        extract: true,
    },
    SideState {
        slots: &[PRIMARY_OUT],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[SECONDARY_OUT],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[PRIMARY_OUT, SECONDARY_OUT],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[PLANT_SLOT],
        insert: true,
        extract: false,
    },
    SideState {
        slots: &[FERTILIZER_SLOT],
        insert: true,
        extract: false,
    },
    SideState {
        slots: &[PLANT_SLOT, FERTILIZER_SLOT, PRIMARY_OUT, SECONDARY_OUT],
        insert: true,
        extract: true,
    },
];

/// Default sides: bottom state 3, top state 1, the rest state 2 (`defaultSides`).
const DEFAULT_SIDES: [usize; 6] = [3, 1, 2, 2, 2, 2];

/// One plant row of `addDefaultRecipes`: `addDefaultRecipe(input, output, secondary, chance)`.
/// Every row is on (the config toggles default to true).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlantRecipe {
    pub input: &'static str,
    pub output: &'static str,
    pub output_count: u32,
    pub secondary: Option<&'static str>,
    /// Percent; 100 or more always gives the secondary.
    pub chance: u32,
}

/// `InsolatorManager#addDefaultRecipes`. The 1.7 names: wheat seeds, potato, carrot (`field_151172_bF`),
/// poisonous potato (`field_151170_bI`), dye meta 3 (cocoa beans), reeds, cactus, vine, lily pad,
/// pumpkin seeds, melon seeds.
pub const PLANT_RECIPES: &[PlantRecipe] = &[
    PlantRecipe {
        input: "minecraft:wheat_seeds",
        output: "minecraft:wheat",
        output_count: 1,
        secondary: Some("minecraft:wheat_seeds"),
        chance: 150,
    },
    PlantRecipe {
        input: "minecraft:potato",
        output: "minecraft:potato",
        output_count: 3,
        secondary: Some("minecraft:poisonous_potato"),
        chance: 2,
    },
    PlantRecipe {
        input: "minecraft:carrot",
        output: "minecraft:carrot",
        output_count: 3,
        secondary: None,
        chance: 0,
    },
    PlantRecipe {
        input: "minecraft:cocoa_beans",
        output: "minecraft:cocoa_beans",
        output_count: 3,
        secondary: None,
        chance: 0,
    },
    PlantRecipe {
        input: "minecraft:sugar_cane",
        output: "minecraft:sugar_cane",
        output_count: 2,
        secondary: None,
        chance: 0,
    },
    PlantRecipe {
        input: "minecraft:cactus",
        output: "minecraft:cactus",
        output_count: 2,
        secondary: None,
        chance: 0,
    },
    PlantRecipe {
        input: "minecraft:vine",
        output: "minecraft:vine",
        output_count: 2,
        secondary: None,
        chance: 0,
    },
    PlantRecipe {
        input: "minecraft:lily_pad",
        output: "minecraft:lily_pad",
        output_count: 2,
        secondary: None,
        chance: 0,
    },
    PlantRecipe {
        input: "minecraft:pumpkin_seeds",
        output: "minecraft:pumpkin",
        output_count: 1,
        secondary: None,
        chance: 0,
    },
    PlantRecipe {
        input: "minecraft:melon_seeds",
        output: "minecraft:melon",
        output_count: 1,
        secondary: None,
        chance: 0,
    },
];

pub fn is_fertilizer(id: &str) -> bool {
    id == FERTILIZER || id == RICH_FERTILIZER
}

/// `addDefaultRecipe`'s rich chance: below 100 it is tripled, capped at 100.
fn rich_chance(chance: u32) -> u32 {
    if chance < 100 {
        (chance * CROP_MULTIPLIER).min(100)
    } else {
        chance
    }
}

/// `InsolatorManager.getRecipe(a, b)` in either order: a plant and a fertilizer (or rich fertilizer).
/// `inputs` is (plant, fertilizer).
pub fn recipe_for(a: &str, b: &str) -> Option<Recipe> {
    let (plant, fertilizer) = if is_fertilizer(a) { (b, a) } else { (a, b) };
    let row = PLANT_RECIPES.iter().find(|r| r.input == plant)?;
    let (energy, count, chance) = match fertilizer {
        FERTILIZER => (ENERGY, row.output_count, row.chance),
        RICH_FERTILIZER => (
            ENERGY_RICH,
            row.output_count * CROP_MULTIPLIER,
            rich_chance(row.chance),
        ),
        _ => return None,
    };
    Some(Recipe {
        inputs: vec![ItemStack::new(row.input, 1), ItemStack::new(fertilizer, 1)],
        energy,
        primary: ItemStack::new(row.output, count),
        secondary: row.secondary.map(|id| SecondaryOutput {
            stack: ItemStack::new(id, 1),
            chance,
        }),
        food: false,
        bonus_copy: false,
    })
}

/// `InsolatorManager.addRecipe` takes and `ContainerInsolator` checks: a plant or a fertilizer.
fn is_valid_input(id: &str) -> bool {
    is_fertilizer(id) || PLANT_RECIPES.iter().any(|r| r.input == id)
}

/// The augment chain rule (`installAugment`): levels 1..=3 in order, at most the tier.
fn check_level(current: u8, tier: Tier, level: u8) -> Result<(), AugmentError> {
    if level == 0 || level > MAX_AUGMENT_LEVEL {
        return Err(AugmentError::NoEffect);
    }
    if usize::from(level) > tier.index() {
        return Err(AugmentError::TierTooLow);
    }
    if level <= current {
        return Err(AugmentError::Duplicate);
    }
    if level != current + 1 {
        return Err(AugmentError::ChainBroken);
    }
    Ok(())
}

/// `nextInt(n)`: uniform in `0..n`, and 0 for `n == 0`.
fn below(rng: &mut XorShift64, n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        (rng.next_u64() % u64::from(n)) as u32
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Insolator {
    tier: Tier,
    energy_config: EnergyConfig,
    pub energy: RfBuffer,
    pub inventory: Inventory,
    pub tank: FluidTank,
    pub sides: [usize; 6],
    pub flags: Flags,
    pub redstone: Redstone,
    pub augments: Vec<Augment>,
    /// `lockPrimary`: slot 0 takes fertilizer only. Default off (the original's default is not read).
    pub locked: bool,
    speed_level: u8,
    secondary_level: u8,
    process_mod: u32,
    energy_mod: u32,
    secondary_chance: u32,
    /// What `process_rem` started at.
    process_total: i64,
    process_rem: i64,
    active: bool,
}

impl Insolator {
    /// A new insolator with its config defaults installed (`BlockMachine#initialize`).
    pub fn new(tier: Tier) -> Self {
        let energy_config = EnergyConfig::new(BASE_POWER, tier);
        let transfer = energy_config.max_power * ENERGY_TRANSFER[tier.index()];
        let mut insolator = Self {
            tier,
            energy_config,
            energy: RfBuffer::new(energy_config.max_energy, transfer, transfer),
            inventory: Inventory::new(SLOT_COUNT),
            tank: FluidTank::new(TANK_MB * FLUID_CAPACITY[tier.index()]),
            sides: DEFAULT_SIDES,
            flags: Flags::default(),
            redstone: Redstone::default(),
            augments: Vec::new(),
            locked: false,
            speed_level: 0,
            secondary_level: 0,
            process_mod: 1,
            energy_mod: 1,
            secondary_chance: 100,
            process_total: 0,
            process_rem: 0,
            active: false,
        };
        for augment in crate::augment::machine_defaults() {
            // A new insolator has every slot free and no duplicate: the defaults always fit.
            let _ = insolator.install_augment(augment);
        }
        insolator
    }

    pub const fn tier(&self) -> Tier {
        self.tier
    }

    pub const fn energy_config(&self) -> EnergyConfig {
        self.energy_config
    }

    pub const fn is_active(&self) -> bool {
        self.active
    }

    pub const fn secondary_chance(&self) -> u32 {
        self.secondary_chance
    }

    /// Items moved per auto input or output check.
    pub fn auto_transfer(&self) -> u32 {
        AUTO_TRANSFER[self.tier.index()]
    }

    pub fn side(&self, dir: Direction) -> usize {
        self.sides[dir as usize]
    }

    /// Rejects a state the block does not have.
    pub fn set_side(&mut self, dir: Direction, state: usize) -> bool {
        if state < SIDES.len() {
            self.sides[dir as usize] = state;
            true
        } else {
            false
        }
    }

    pub fn cycle_side(&mut self, dir: Direction) -> usize {
        let next = (self.side(dir) + 1) % SIDES.len();
        self.sides[dir as usize] = next;
        next
    }

    pub fn may_insert(&self, dir: Direction, slot: usize) -> bool {
        SIDES
            .get(self.side(dir))
            .is_some_and(|s| s.insert && s.slots.contains(&slot) && INSERT_SLOTS.contains(&slot))
    }

    pub fn may_extract(&self, dir: Direction, slot: usize) -> bool {
        SIDES
            .get(self.side(dir))
            .is_some_and(|s| s.extract && s.slots.contains(&slot) && EXTRACT_SLOTS.contains(&slot))
    }

    /// Whether slot `slot` takes `id` from a hand or hopper. Locked: slot 0 takes fertilizer and
    /// slot 1 takes plants. Unlocked: both take any valid input (the unlocked slot 1 rule is not read).
    pub fn accepts_item(&self, slot: usize, id: &str) -> bool {
        if !is_valid_input(id) {
            return false;
        }
        match (slot, self.locked) {
            (PLANT_SLOT, true) => is_fertilizer(id),
            (FERTILIZER_SLOT, true) => !is_fertilizer(id),
            (PLANT_SLOT | FERTILIZER_SLOT, false) => true,
            _ => false,
        }
    }

    /// `fill`: the tank is locked to water and takes it from any side.
    pub fn fill(&mut self, fluid: FluidStack, do_fill: bool) -> u32 {
        if fluid.fluid_id != WATER {
            return 0;
        }
        self.tank.fill(fluid, do_fill)
    }

    /// Installs an augment of the kinds an insolator has: speed, secondary, null, storage, the
    /// auto transfers, reconfig sides and redstone control. The rest are refused.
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
                Effect::MachineSpeed => check_level(self.speed_level, self.tier, level)?,
                Effect::MachineSecondary => check_level(self.secondary_level, self.tier, level)?,
                Effect::EnergyStorage => {
                    if level == 0 || level > MAX_AUGMENT_LEVEL {
                        return Err(AugmentError::NoEffect);
                    }
                }
                Effect::FurnaceFood => continue,
                _ => {}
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
        self.secondary_level = 0;
        self.process_mod = 1;
        self.energy_mod = 1;
        self.secondary_chance = 100;
        self.flags = Flags::default();
        self.energy.capacity_rf = self.energy_config.max_energy;
        for augment in &self.augments {
            for &(effect, level) in &augment.effects {
                if level == 0 {
                    continue;
                }
                let level = level.min(MAX_AUGMENT_LEVEL);
                let idx = usize::from(level);
                match effect {
                    Effect::MachineSpeed => {
                        self.speed_level = self.speed_level.max(level);
                        self.process_mod = self.process_mod.max(SPEED_PROCESS_MOD[idx]);
                        self.energy_mod = self.energy_mod.max(SPEED_ENERGY_MOD[idx]);
                    }
                    Effect::MachineSecondary => {
                        self.secondary_level = self.secondary_level.max(level);
                        self.secondary_chance =
                            self.secondary_chance.saturating_sub(SECONDARY_MOD[idx]);
                    }
                    Effect::EnergyStorage => {
                        let grown = self.energy_config.max_energy * STORAGE_MOD[idx];
                        self.energy.capacity_rf = self.energy.capacity_rf.max(grown);
                    }
                    Effect::MachineNull => self.flags.secondary_null = true,
                    Effect::AutoOutput => self.flags.auto_output = true,
                    Effect::AutoInput => self.flags.auto_input = true,
                    Effect::ReconfigSides => self.flags.reconfig_sides = true,
                    Effect::RedstoneControl => self.flags.redstone_control = true,
                    Effect::FurnaceFood => {}
                }
            }
        }
        self.energy.stored_rf = self.energy.stored_rf.min(self.energy.capacity_rf);
    }

    /// `getScaledProgress`: `scale` times the share of the process done (0 when idle).
    pub fn progress_scaled(&self, scale: u32) -> u32 {
        if !self.active || self.process_total <= 0 {
            return 0;
        }
        let done = (self.process_total - self.process_rem).clamp(0, self.process_total);
        u32::try_from(done * i64::from(scale) / self.process_total).unwrap_or(scale)
    }

    /// `getScaledSpeed`: the speed the stored power allows (0 when idle).
    pub fn speed_scaled(&self, scale: u32) -> u32 {
        if !self.active || self.energy_config.max_power == 0 {
            return 0;
        }
        let burn = self.energy_config.burn_per_tick(self.energy.stored_rf);
        u32::try_from(burn * u64::from(scale) / self.energy_config.max_power).unwrap_or(scale)
    }

    /// One server tick, as `TileInsolator#func_145845_h`. `input.recipe` comes from `recipe_for`
    /// on the two input slots. Auto input and output (the hooks' job) follow a `Finished` step.
    pub fn tick(&mut self, input: TickInput<'_>, rng: &mut XorShift64) -> Step {
        let runs = self.redstone.allows(input.powered);

        if self.active {
            if self.process_rem > 0 {
                let burn = i64::try_from(self.energy_config.burn_per_tick(self.energy.stored_rf))
                    .unwrap_or(i64::MAX);
                self.adjust(-burn * i64::from(self.energy_mod));
                self.process_rem -= burn * i64::from(self.process_mod);
                // The tank pays a tenth of the power per tick (`calcEnergy * processMod / 10`).
                let drain = u32::try_from(burn * i64::from(self.process_mod) / 10).unwrap_or(0);
                self.tank.drain(drain, true);
            }
            if self.process_rem > 0 {
                return Step::Running;
            }
            // Without a valid recipe the original never finishes; the machine waits.
            let Some(recipe) = input.recipe.filter(|r| self.accepts(r)) else {
                return Step::Running;
            };

            self.finish(recipe, rng);
            // Overspent (negative) remainder is refunded; underspent is not charged.
            self.adjust(
                -self.process_rem * i64::from(self.energy_mod) / i64::from(self.process_mod),
            );
            if runs && self.can_start(recipe) {
                self.process_total = i64::try_from(recipe.energy).unwrap_or(i64::MAX);
                self.process_rem = self.process_total;
            } else {
                self.active = false;
            }
            return Step::Finished;
        }

        if runs && input.start_check {
            if let Some(recipe) = input.recipe.filter(|r| self.can_start(r)) {
                // Starting costs no energy on its own tick, as in the original.
                self.process_total = i64::try_from(recipe.energy).unwrap_or(i64::MAX);
                self.process_rem = self.process_total;
                self.active = true;
                return Step::Started;
            }
        }
        Step::Idle
    }

    fn can_start(&self, recipe: &Recipe) -> bool {
        if !self.accepts(recipe) {
            return false;
        }
        let needed =
            recipe.energy.saturating_mul(u64::from(self.energy_mod)) / u64::from(self.process_mod);
        if self.energy.stored_rf < needed {
            return false;
        }
        // `canStart`: the tank holds a tenth of the recipe energy.
        if u64::from(self.tank.amount_mb()) < recipe.energy / 10 {
            return false;
        }
        if let (Some(secondary), false) = (recipe.secondary.as_ref(), self.flags.secondary_null) {
            if let Some(Some(existing)) = self.inventory.slots.get(SECONDARY_OUT) {
                let total = existing.count.saturating_add(secondary.stack.count);
                if !existing.can_merge(&secondary.stack) || total > secondary.stack.max_stack_size {
                    return false;
                }
            }
        }
        self.output_fits(&recipe.primary)
    }

    /// The original's `hasValidInput`: both inputs are in the slots, in either order.
    fn accepts(&self, recipe: &Recipe) -> bool {
        self.input_map(recipe).is_some()
    }

    fn input_map(&self, recipe: &Recipe) -> Option<[usize; 2]> {
        [DIRECT, REVERSED]
            .into_iter()
            .find(|slots| self.holds(&recipe.inputs, slots))
    }

    fn holds(&self, wanted: &[ItemStack], slots: &[usize; 2]) -> bool {
        wanted.len() == 2
            && wanted.iter().zip(slots).all(|(want, &slot)| {
                matches!(
                    self.inventory.slots.get(slot),
                    Some(Some(have))
                        if have.item_id == want.item_id
                            && have.damage == want.damage
                            && have.count >= want.count
                )
            })
    }

    fn output_fits(&self, out: &ItemStack) -> bool {
        let room = match self.inventory.slots.get(PRIMARY_OUT) {
            Some(None) => out.max_stack_size,
            Some(Some(stack)) if stack.can_merge(out) => {
                stack.max_stack_size.saturating_sub(stack.count)
            }
            _ => 0,
        };
        room >= out.count
    }

    fn finish(&mut self, recipe: &Recipe, rng: &mut XorShift64) {
        let Some(inputs) = self.input_map(recipe) else {
            return;
        };

        self.inventory
            .insert_into_slots(recipe.primary.clone(), &[PRIMARY_OUT]);
        if let Some(secondary) = recipe.secondary.as_ref() {
            let copies = self.secondary_copies(secondary.chance, rng);
            if copies > 0 {
                let mut stack = secondary.stack.clone();
                stack.count = stack.count.saturating_mul(copies);
                self.inventory.insert_into_slots(stack, &[SECONDARY_OUT]);
            }
        }

        for (want, slot) in recipe.inputs.iter().zip(inputs) {
            let emptied = match self.inventory.slots.get_mut(slot) {
                Some(Some(stack)) => {
                    stack.count = stack.count.saturating_sub(want.count);
                    stack.count == 0
                }
                _ => false,
            };
            if emptied {
                self.inventory.slots[slot] = None;
            }
        }
    }

    /// Copies of the secondary output: 0, 1 or 2 (`TileInsolator#processFinish`'s two rolls).
    fn secondary_copies(&self, chance: u32, rng: &mut XorShift64) -> u32 {
        if chance < 100 && below(rng, self.secondary_chance) >= chance {
            return 0;
        }
        let mut copies = 1;
        if self.secondary_chance < chance
            && below(rng, self.secondary_chance) < chance - self.secondary_chance
        {
            copies += 1;
        }
        copies
    }

    fn adjust(&mut self, delta: i64) {
        let capacity = i64::try_from(self.energy.capacity_rf).unwrap_or(i64::MAX);
        let stored = i64::try_from(self.energy.stored_rf).unwrap_or(i64::MAX);
        let next = (stored + delta).clamp(0, capacity);
        self.energy.stored_rf = u64::try_from(next).unwrap_or(0);
    }
}
