//! One rule engine for the item machines (furnace, pulverizer, sawmill, smelter). Power, tiers,
//! augments, sides and the process are shared; a machine is only its [`Spec`] row.
//! Numbers come from the 4.1.5 `TileMachineBase` tables and each `Tile*#initialize`.

use rekkit_core::energy::RfBuffer;
use rekkit_core::inventory::{Inventory, ItemStack};
use rekkit_core::side::Direction;
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};

// Indexed by tier: basic, hardened, reinforced, resonant.
const CAPACITY_FACTOR: [u64; 4] = [2, 3, 4, 5];
const TRANSFER_FACTOR: [u64; 4] = [3, 6, 12, 24];
const AUTO_TRANSFER: [u32; 4] = [8, 16, 32, 64];
pub const AUGMENT_SLOTS: [usize; 4] = [3, 4, 5, 6];

// Indexed by augment level 1..=3; index 0 is never read.
pub(crate) const SPEED_PROCESS_MOD: [u32; 4] = [1, 2, 4, 8];
pub(crate) const SPEED_ENERGY_MOD: [u32; 4] = [1, 3, 8, 20];
const SECONDARY_MOD: [u32; 4] = [0, 10, 15, 20];
pub const STORAGE_MOD: [u64; 4] = [1, 2, 4, 8];
const MAX_AUGMENT_LEVEL: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    Basic,
    Hardened,
    Reinforced,
    Resonant,
}

impl Tier {
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// The energy transfer multiplier of `tier` (`TileMachineBase` ENERGY_TRANSFER).
pub fn transfer_factor(tier: Tier) -> u64 {
    TRANSFER_FACTOR[tier.index()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Furnace,
    Pulverizer,
    Sawmill,
    Smelter,
}

impl Kind {
    pub fn spec(self) -> &'static Spec {
        match self {
            Self::Furnace => &FURNACE,
            Self::Pulverizer => &PULVERIZER,
            Self::Sawmill => &SAWMILL,
            Self::Smelter => &SMELTER,
        }
    }
}

/// Whether a secondary output may take the augment's second copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BonusCopy {
    Never,
    Always,
    /// Sawmill: only the recipes marked `bonus_copy` (sawdust).
    Marked,
}

/// One side state: which slots it reaches and whether it inserts and/or extracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SideState {
    pub slots: &'static [usize],
    pub insert: bool,
    pub extract: bool,
}

const NONE: SideState = SideState {
    slots: &[],
    insert: false,
    extract: false,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    pub base_power: u64,
    pub block_meta: u8,
    pub light: u8,
    pub slot_count: usize,
    pub input_slots: &'static [usize],
    pub output_slots: &'static [usize],
    pub secondary_slot: Option<usize>,
    pub charge_slot: usize,
    pub insert_slots: &'static [usize],
    pub extract_slots: &'static [usize],
    pub sides: &'static [SideState],
    pub default_sides: [usize; 6],
    pub bonus_copy: BonusCopy,
    pub food_augment: bool,
}

impl Spec {
    pub fn may_insert(&self, state: usize, slot: usize) -> bool {
        self.sides
            .get(state)
            .is_some_and(|s| s.insert && s.slots.contains(&slot))
            && self.insert_slots.contains(&slot)
    }

    pub fn may_extract(&self, state: usize, slot: usize) -> bool {
        self.sides
            .get(state)
            .is_some_and(|s| s.extract && s.slots.contains(&slot))
            && self.extract_slots.contains(&slot)
    }
}

const FURNACE_SIDES: [SideState; 4] = [
    NONE,
    SideState {
        slots: &[0],
        insert: true,
        extract: true,
    },
    SideState {
        slots: &[1],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[0, 1],
        insert: true,
        extract: true,
    },
];

const CRUSHER_SIDES: [SideState; 6] = [
    NONE,
    SideState {
        slots: &[0],
        insert: true,
        extract: true,
    },
    SideState {
        slots: &[1, 2],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[3],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[1, 2, 3],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[0, 1, 2, 3],
        insert: true,
        extract: true,
    },
];

const SMELTER_SIDES: [SideState; 8] = [
    NONE,
    SideState {
        slots: &[0, 1],
        insert: true,
        extract: true,
    },
    SideState {
        slots: &[2, 3],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[4],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[2, 3, 4],
        insert: false,
        extract: true,
    },
    SideState {
        slots: &[0],
        insert: true,
        extract: false,
    },
    SideState {
        slots: &[1],
        insert: true,
        extract: false,
    },
    SideState {
        slots: &[0, 1, 2, 3, 4],
        insert: true,
        extract: true,
    },
];

const FURNACE: Spec = Spec {
    base_power: 20,
    block_meta: 0,
    light: 14,
    slot_count: 3,
    input_slots: &[0],
    output_slots: &[1],
    secondary_slot: None,
    charge_slot: 2,
    insert_slots: &[0],
    extract_slots: &[0, 1],
    sides: &FURNACE_SIDES,
    default_sides: [1, 1, 2, 2, 2, 2],
    bonus_copy: BonusCopy::Never,
    food_augment: true,
};

const PULVERIZER: Spec = Spec {
    base_power: 40,
    block_meta: 1,
    light: 0,
    slot_count: 5,
    input_slots: &[0],
    output_slots: &[1, 2],
    secondary_slot: Some(3),
    charge_slot: 4,
    insert_slots: &[0],
    extract_slots: &[0, 1, 2, 3],
    sides: &CRUSHER_SIDES,
    default_sides: [3, 1, 2, 2, 2, 2],
    bonus_copy: BonusCopy::Never,
    food_augment: false,
};

const SAWMILL: Spec = Spec {
    base_power: 20,
    block_meta: 2,
    light: 0,
    slot_count: 5,
    input_slots: &[0],
    output_slots: &[1, 2],
    secondary_slot: Some(3),
    charge_slot: 4,
    insert_slots: &[0],
    extract_slots: &[0, 1, 2, 3],
    sides: &CRUSHER_SIDES,
    default_sides: [3, 1, 2, 2, 2, 2],
    bonus_copy: BonusCopy::Marked,
    food_augment: false,
};

const SMELTER: Spec = Spec {
    base_power: 40,
    block_meta: 3,
    light: 15,
    slot_count: 6,
    input_slots: &[0, 1],
    output_slots: &[2, 3],
    secondary_slot: Some(4),
    charge_slot: 5,
    insert_slots: &[0, 1],
    extract_slots: &[0, 1, 2, 3, 4],
    sides: &SMELTER_SIDES,
    default_sides: [3, 1, 2, 2, 2, 2],
    bonus_copy: BonusCopy::Always,
    food_augment: false,
};

/// Recipes are data (JSON later); the engine only reads this shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipe {
    /// In the original's order: the smelter's primary input first.
    pub inputs: Vec<ItemStack>,
    /// RF the process costs before augments (the original's `getEnergy`).
    pub energy: u64,
    pub primary: ItemStack,
    pub secondary: Option<SecondaryOutput>,
    /// The input is food: the furnace's food augment accepts only these.
    #[serde(default)]
    pub food: bool,
    /// Sawmill sawdust rule: this secondary may take the augment's second copy.
    #[serde(default)]
    pub bonus_copy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecondaryOutput {
    pub stack: ItemStack,
    /// Percent, 0..=100 and above; 100 or more always gives the output.
    pub chance: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnergyConfig {
    pub max_energy: u64,
    pub max_power: u64,
    pub min_power: u64,
    pub max_power_level: u64,
    pub min_power_level: u64,
    pub energy_ramp: u64,
}

impl EnergyConfig {
    /// A new machine: `setParamsPower(base)`, then the tier's `onLevelChange`.
    pub fn new(base_power: u64, tier: Tier) -> Self {
        let max_energy = base_power * 1200 * CAPACITY_FACTOR[tier.index()] / 2;
        Self::from_params(base_power / 4, base_power, max_energy)
    }

    fn from_params(min_power: u64, max_power: u64, max_energy: u64) -> Self {
        let max_power_level = max_energy * 8 / 10;
        let energy_ramp = max_power_level.checked_div(max_power).unwrap_or(0);
        Self {
            max_energy,
            max_power,
            min_power,
            max_power_level,
            min_power_level: min_power * energy_ramp,
            energy_ramp,
        }
    }

    /// `calcEnergy`: RF burned this tick by an active machine holding `stored`.
    pub fn burn_per_tick(&self, stored: u64) -> u64 {
        if stored > self.max_power_level {
            self.max_power
        } else if stored < self.min_power_level {
            self.min_power
        } else {
            stored.checked_div(self.energy_ramp).unwrap_or(0)
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Redstone {
    #[default]
    Disabled,
    High,
    Low,
}

impl Redstone {
    /// The button's cycle: Disabled, Low, High, Disabled.
    pub const fn next(self) -> Self {
        match self {
            Self::Disabled => Self::Low,
            Self::Low => Self::High,
            Self::High => Self::Disabled,
        }
    }

    pub const fn allows(self, powered: bool) -> bool {
        match self {
            Self::Disabled => true,
            Self::High => powered,
            Self::Low => !powered,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    MachineSpeed,
    MachineSecondary,
    EnergyStorage,
    MachineNull,
    FurnaceFood,
    AutoOutput,
    AutoInput,
    ReconfigSides,
    RedstoneControl,
}

/// One augment item: each effect it carries with its level (0 means the effect is absent).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Augment {
    pub effects: Vec<(Effect, u8)>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flags {
    pub auto_output: bool,
    pub auto_input: bool,
    pub reconfig_sides: bool,
    pub redstone_control: bool,
    pub secondary_null: bool,
    pub food: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AugmentError {
    /// Nothing in the augment applies to this machine.
    NoEffect,
    TierTooLow,
    Duplicate,
    ChainBroken,
    SlotsFull,
}

/// What `tick` did this tick. `Finished` is when the hooks run the auto input and output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Idle,
    Started,
    Running,
    Finished,
}

#[derive(Debug, Clone, Copy)]
pub struct TickInput<'a> {
    pub powered: bool,
    /// The original's `timeCheckEighth`: the moment an idle machine may start.
    pub start_check: bool,
    /// The recipe for the current inventory, from the recipe data, if any.
    pub recipe: Option<&'a Recipe>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    kind: Kind,
    tier: Tier,
    energy_config: EnergyConfig,
    pub inventory: Inventory,
    pub energy: RfBuffer,
    pub sides: [usize; 6],
    pub augments: Vec<Augment>,
    pub flags: Flags,
    pub redstone: Redstone,
    process_mod: u32,
    energy_mod: u32,
    secondary_chance: u32,
    /// What `process_rem` started at.
    process_total: i64,
    process_rem: i64,
    active: bool,
}

impl Machine {
    /// A new machine with its config defaults installed (`BlockMachine#initialize`).
    pub fn new(kind: Kind, tier: Tier) -> Self {
        let spec = kind.spec();
        let energy_config = EnergyConfig::new(spec.base_power, tier);
        let transfer = energy_config.max_power * TRANSFER_FACTOR[tier.index()];
        let mut machine = Self {
            kind,
            tier,
            energy_config,
            inventory: Inventory::new(spec.slot_count),
            energy: RfBuffer::new(energy_config.max_energy, transfer, transfer),
            sides: spec.default_sides,
            augments: Vec::new(),
            flags: Flags::default(),
            redstone: Redstone::default(),
            process_mod: 1,
            energy_mod: 1,
            secondary_chance: 100,
            process_total: 0,
            process_rem: 0,
            active: false,
        };
        for augment in crate::augment::machine_defaults() {
            // A new machine has every slot free and no duplicate: the defaults always fit.
            let _ = machine.install_augment(augment);
        }
        machine
    }

    pub const fn kind(&self) -> Kind {
        self.kind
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

    /// Rejects a state the kind does not have.
    pub fn set_side(&mut self, dir: Direction, state: usize) -> bool {
        if state < self.kind.spec().sides.len() {
            self.sides[dir as usize] = state;
            true
        } else {
            false
        }
    }

    pub fn cycle_side(&mut self, dir: Direction) -> usize {
        let states = self.kind.spec().sides.len();
        let next = (self.side(dir) + 1) % states;
        self.sides[dir as usize] = next;
        next
    }

    pub fn may_insert(&self, dir: Direction, slot: usize) -> bool {
        self.kind.spec().may_insert(self.side(dir), slot)
    }

    pub fn may_extract(&self, dir: Direction, slot: usize) -> bool {
        self.kind.spec().may_extract(self.side(dir), slot)
    }

    pub fn install_augment(&mut self, augment: Augment) -> Result<(), AugmentError> {
        let tier = self.tier.index();
        let mut applies = false;
        for &(effect, raw_level) in &augment.effects {
            if raw_level == 0 {
                continue;
            }
            let level = raw_level.min(MAX_AUGMENT_LEVEL);
            match effect {
                Effect::MachineSpeed | Effect::MachineSecondary | Effect::EnergyStorage => {
                    if usize::from(level) > tier {
                        return Err(AugmentError::TierTooLow);
                    }
                    if self.has_augment(effect, level) {
                        return Err(AugmentError::Duplicate);
                    }
                    if !(1..level).all(|lower| self.has_augment(effect, lower)) {
                        return Err(AugmentError::ChainBroken);
                    }
                    applies = true;
                }
                Effect::FurnaceFood => applies |= self.kind == Kind::Furnace,
                _ => applies = true,
            }
        }
        if !applies {
            return Err(AugmentError::NoEffect);
        }
        if self.augments.len() >= AUGMENT_SLOTS[tier] {
            return Err(AugmentError::SlotsFull);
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
        self.process_mod = 1;
        self.energy_mod = 1;
        self.secondary_chance = 100;
        self.flags = Flags::default();
        self.energy.capacity_rf = self.energy_config.max_energy;
        for augment in &self.augments {
            for &(effect, raw_level) in &augment.effects {
                if raw_level == 0 {
                    continue;
                }
                let idx = usize::from(raw_level.min(MAX_AUGMENT_LEVEL));
                match effect {
                    Effect::MachineSpeed => {
                        self.process_mod = self.process_mod.max(SPEED_PROCESS_MOD[idx]);
                        self.energy_mod = self.energy_mod.max(SPEED_ENERGY_MOD[idx]);
                    }
                    Effect::MachineSecondary => {
                        self.secondary_chance =
                            self.secondary_chance.saturating_sub(SECONDARY_MOD[idx]);
                    }
                    Effect::EnergyStorage => {
                        let grown = self.energy_config.max_energy * STORAGE_MOD[idx];
                        self.energy.capacity_rf = self.energy.capacity_rf.max(grown);
                    }
                    Effect::MachineNull => self.flags.secondary_null = true,
                    Effect::FurnaceFood => {
                        if self.kind == Kind::Furnace {
                            self.flags.food = true;
                        }
                    }
                    Effect::AutoOutput => self.flags.auto_output = true,
                    Effect::AutoInput => self.flags.auto_input = true,
                    Effect::ReconfigSides => self.flags.reconfig_sides = true,
                    Effect::RedstoneControl => self.flags.redstone_control = true,
                }
            }
        }
        if !self.flags.redstone_control {
            self.redstone = Redstone::Disabled;
        }
        self.energy.stored_rf = self.energy.stored_rf.min(self.energy.capacity_rf);
    }

    /// One server tick. The hooks call this only on the server.
    pub fn tick(&mut self, input: TickInput<'_>, rng: &mut XorShift64) -> Step {
        let runs = self.redstone.allows(input.powered);

        if self.active {
            if self.process_rem > 0 {
                let burn = self.energy_config.burn_per_tick(self.energy.stored_rf);
                let burn = i64::try_from(burn).unwrap_or(i64::MAX);
                self.adjust(-burn * i64::from(self.energy_mod));
                self.process_rem -= burn * i64::from(self.process_mod);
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
                self.process_total = self.process_max(recipe);
                self.process_rem = self.process_total;
            } else {
                self.active = false;
            }
            return Step::Finished;
        }

        if runs && input.start_check {
            if let Some(recipe) = input.recipe.filter(|r| self.can_start(r)) {
                // Starting costs no energy on its own tick, as in the original.
                self.process_total = self.process_max(recipe);
                self.process_rem = self.process_total;
                self.active = true;
                return Step::Started;
            }
        }
        Step::Idle
    }

    /// How far the process is, 0 when idle and `scale` when done (the screen's arrow).
    pub fn progress_scaled(&self, scale: u32) -> u32 {
        if !self.active || self.process_total <= 0 {
            return 0;
        }
        let done = (self.process_total - self.process_rem).clamp(0, self.process_total);
        u32::try_from(done * i64::from(scale) / self.process_total).unwrap_or(scale)
    }

    /// The speed the power allows, 0 when idle (`getScaledSpeed`, the screen's flame).
    pub fn speed_scaled(&self, scale: u32) -> u32 {
        if !self.active || self.energy_config.max_power == 0 {
            return 0;
        }
        let burn = self.energy_config.burn_per_tick(self.energy.stored_rf);
        u32::try_from(burn * u64::from(scale) / self.energy_config.max_power).unwrap_or(scale)
    }

    fn process_max(&self, recipe: &Recipe) -> i64 {
        let max = i64::try_from(recipe.energy).unwrap_or(i64::MAX);
        if self.flags.food {
            max / 2
        } else {
            max
        }
    }

    fn adjust(&mut self, delta: i64) {
        let capacity = i64::try_from(self.energy.capacity_rf).unwrap_or(i64::MAX);
        let stored = i64::try_from(self.energy.stored_rf).unwrap_or(i64::MAX);
        let next = (stored + delta).clamp(0, capacity);
        self.energy.stored_rf = u64::try_from(next).unwrap_or(0);
    }

    fn has_augment(&self, effect: Effect, level: u8) -> bool {
        self.augments.iter().any(|a| {
            a.effects
                .iter()
                .any(|&(e, l)| e == effect && l.min(MAX_AUGMENT_LEVEL) == level)
        })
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
        let spec = self.kind.spec();
        if let (Some(secondary), Some(slot), false) = (
            recipe.secondary.as_ref(),
            spec.secondary_slot,
            self.flags.secondary_null,
        ) {
            if let Some(Some(existing)) = self.inventory.slots.get(slot) {
                let total = existing.count.saturating_add(secondary.stack.count);
                if !existing.can_merge(&secondary.stack) || total > secondary.stack.max_stack_size {
                    return false;
                }
            }
        }
        self.output_fits(spec.output_slots, &recipe.primary)
    }

    /// The original's `hasValidInput`, which is also what gates a start.
    fn accepts(&self, recipe: &Recipe) -> bool {
        if self.flags.food && !recipe.food {
            return false;
        }
        self.input_map(recipe).is_some()
    }

    /// Slot for each recipe input. A two-input recipe may be found in either order.
    fn input_map(&self, recipe: &Recipe) -> Option<Vec<usize>> {
        let direct: Vec<usize> = self.kind.spec().input_slots.to_vec();
        if self.holds(&recipe.inputs, &direct) {
            return Some(direct);
        }
        let reversed: Vec<usize> = direct.iter().rev().copied().collect();
        (direct.len() == 2 && self.holds(&recipe.inputs, &reversed)).then_some(reversed)
    }

    fn holds(&self, wanted: &[ItemStack], slots: &[usize]) -> bool {
        wanted.len() == slots.len()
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

    fn output_fits(&self, slots: &[usize], out: &ItemStack) -> bool {
        let free: u32 = slots
            .iter()
            .map(|&slot| match self.inventory.slots.get(slot) {
                Some(None) => out.max_stack_size,
                Some(Some(stack)) if stack.can_merge(out) => {
                    stack.max_stack_size.saturating_sub(stack.count)
                }
                _ => 0,
            })
            .fold(0, u32::saturating_add);
        free >= out.count
    }

    fn finish(&mut self, recipe: &Recipe, rng: &mut XorShift64) {
        let spec = self.kind.spec();
        let Some(inputs) = self.input_map(recipe) else {
            return;
        };

        self.inventory
            .insert_into_slots(recipe.primary.clone(), spec.output_slots);
        // Furnace food augment: a food output doubles while the slot has room.
        if self.flags.food && recipe.food {
            let room = spec
                .output_slots
                .first()
                .and_then(|&slot| self.inventory.slots.get(slot))
                .and_then(Option::as_ref)
                .is_some_and(|out| out.count < out.max_stack_size);
            if room {
                self.inventory
                    .insert_into_slots(recipe.primary.clone(), spec.output_slots);
            }
        }

        if let (Some(secondary), Some(slot)) = (recipe.secondary.as_ref(), spec.secondary_slot) {
            let bonus_allowed = match spec.bonus_copy {
                BonusCopy::Never => false,
                BonusCopy::Always => true,
                BonusCopy::Marked => recipe.bonus_copy,
            };
            let copies = self.secondary_copies(secondary.chance, bonus_allowed, rng);
            if copies > 0 {
                let mut stack = secondary.stack.clone();
                stack.count = stack.count.saturating_mul(copies);
                self.inventory.insert_into_slots(stack, &[slot]);
            }
        }

        for (want, &slot) in recipe.inputs.iter().zip(&inputs) {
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

    /// Copies of the secondary output this process makes: 0, 1 or 2.
    fn secondary_copies(&self, chance: u32, bonus_allowed: bool, rng: &mut XorShift64) -> u32 {
        if chance < 100 && below(rng, self.secondary_chance) >= chance {
            return 0;
        }
        let mut copies = 1;
        if bonus_allowed
            && self.secondary_chance < chance
            && below(rng, self.secondary_chance) < chance - self.secondary_chance
        {
            copies += 1;
        }
        copies
    }
}

/// `nextInt(n)`: uniform in `0..n`, and 0 for `n == 0` rather than a panic.
fn below(rng: &mut XorShift64, n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        (rng.next_u64() % u64::from(n)) as u32
    }
}
