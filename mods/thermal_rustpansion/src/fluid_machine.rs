//! Thermal Rustpansion 4.1.5's fluid machines without the engine: Magma Crucible, Fluid Transposer,
//! Glacial Precipitator, Igneous Extruder and Energetic Infuser (TileCharger). Sides, tanks, energy
//! and the tick order come from each `Tile*#initialize` and `TileMachineBase`; the recipe tables
//! from the `*Manager#addDefaultRecipes` methods and the Extruder and Precipitator arrays.

use std::sync::LazyLock;

use rekkit_core::energy::RfBuffer;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::inventory::{Inventory, ItemStack};
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::augment;
use crate::carried;
use crate::machine::{
    AugmentError, EnergyConfig, Flags, Redstone, SideState, Step, Tier, AUGMENT_SLOTS,
    SPEED_ENERGY_MOD, SPEED_PROCESS_MOD,
};
use crate::tool;

const WATER: &str = "minecraft:water";
const LAVA: &str = "minecraft:lava";

// Indexed by tier, as in machine.rs (`TileMachineBase` ENERGY_CAPACITY, ENERGY_TRANSFER, FLUID_CAPACITY).
const ENERGY_CAPACITY: [u64; 4] = [2, 3, 4, 5];
const ENERGY_TRANSFER: [u64; 4] = [3, 6, 12, 24];
const FLUID_CAPACITY: [u32; 4] = [1, 2, 4, 8];
// `TileMachineBase` AUTO_TRANSFER per tier (the same table as `machine.rs`).
const AUTO_TRANSFER: [u32; 4] = [8, 16, 32, 64];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FluidKind {
    Crucible,
    Transposer,
    Precipitator,
    Extruder,
    Charger,
}

impl FluidKind {
    pub fn spec(self) -> &'static FluidSpec {
        match self {
            Self::Crucible => &CRUCIBLE,
            Self::Transposer => &TRANSPOSER,
            Self::Precipitator => &PRECIPITATOR,
            Self::Extruder => &EXTRUDER,
            Self::Charger => &CHARGER,
        }
    }
}

/// One machine's layout. `fluid_in` and `fluid_out` name the side states that move fluid; the
/// other states only move items through `sides`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FluidSpec {
    /// The `Machine.*` BasePower config default (`setParamsPower` or the machine's own formula).
    pub base_power: u64,
    pub slot_count: usize,
    pub insert_slots: &'static [usize],
    pub extract_slots: &'static [usize],
    pub sides: &'static [SideState],
    pub fluid_in: &'static [usize],
    pub fluid_out: &'static [usize],
    pub default_sides: [usize; 6],
    /// Base tank capacities in mB, scaled by `FLUID_CAPACITY[tier]`.
    pub tanks_mb: &'static [u32],
}

const NO_SIDE: SideState = SideState {
    slots: &[],
    insert: false,
    extract: false,
};
const ITEM_IN_0: SideState = SideState {
    slots: &[0],
    insert: true,
    extract: true,
};
const ITEM_OUT_2: SideState = SideState {
    slots: &[2],
    insert: false,
    extract: true,
};
const ITEM_IN_0_OUT_2: SideState = SideState {
    slots: &[0, 2],
    insert: true,
    extract: true,
};
const FLUID_IN: SideState = SideState {
    slots: &[],
    insert: true,
    extract: false,
};
const ITEM_OUT_0: SideState = SideState {
    slots: &[0],
    insert: false,
    extract: true,
};

// Side states as the `sideCache` index, from each `slotGroups`/`allow*Side` table.
const CRUCIBLE_SIDES: [SideState; 4] = [NO_SIDE, ITEM_IN_0, NO_SIDE, ITEM_IN_0];
const TRANSPOSER_SIDES: [SideState; 6] = [
    NO_SIDE,
    ITEM_IN_0,
    ITEM_OUT_2,
    NO_SIDE,
    ITEM_OUT_2,
    ITEM_IN_0_OUT_2,
];
const PRECIPITATOR_SIDES: [SideState; 4] = [NO_SIDE, FLUID_IN, ITEM_OUT_0, ITEM_OUT_0];
const CHARGER_SIDES: [SideState; 4] = [NO_SIDE, ITEM_IN_0, ITEM_OUT_2, ITEM_IN_0_OUT_2];

const CRUCIBLE: FluidSpec = FluidSpec {
    base_power: 400,
    slot_count: 2,
    insert_slots: &[0],
    extract_slots: &[0],
    sides: &CRUCIBLE_SIDES,
    fluid_in: &[],
    fluid_out: &[2],
    default_sides: [1, 1, 2, 2, 2, 2],
    tanks_mb: &[10_000],
};
const TRANSPOSER: FluidSpec = FluidSpec {
    base_power: 40,
    slot_count: 4,
    insert_slots: &[0],
    extract_slots: &[0, 2],
    sides: &TRANSPOSER_SIDES,
    fluid_in: &[1],
    fluid_out: &[3],
    default_sides: [3, 1, 2, 2, 2, 2],
    tanks_mb: &[10_000],
};
const PRECIPITATOR: FluidSpec = FluidSpec {
    base_power: 20,
    slot_count: 2,
    insert_slots: &[],
    extract_slots: &[0],
    sides: &PRECIPITATOR_SIDES,
    fluid_in: &[1],
    fluid_out: &[],
    default_sides: [1, 1, 2, 2, 2, 2],
    tanks_mb: &[4_000],
};
const EXTRUDER: FluidSpec = FluidSpec {
    base_power: 0,
    slot_count: 2,
    insert_slots: &[],
    extract_slots: &[0],
    sides: &PRECIPITATOR_SIDES,
    fluid_in: &[1],
    fluid_out: &[],
    default_sides: [1, 1, 2, 2, 2, 2],
    tanks_mb: &[4_000, 4_000],
};
const CHARGER: FluidSpec = FluidSpec {
    base_power: 8000,
    slot_count: 4,
    insert_slots: &[0],
    extract_slots: &[0, 2],
    sides: &CHARGER_SIDES,
    fluid_in: &[],
    fluid_out: &[],
    default_sides: [1, 1, 2, 2, 2, 2],
    tanks_mb: &[],
};

/// `CrucibleManager` entry: `item` burned for `energy` RF makes `mb` of `fluid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrucibleRecipe {
    pub item: &'static str,
    pub energy: u64,
    pub fluid: &'static str,
    pub mb: u32,
}

/// `CrucibleManager#addDefaultRecipes`. Netherrack and blaze rod use their config defaults.
pub const CRUCIBLE_RECIPES: &[CrucibleRecipe] = &[
    CrucibleRecipe {
        item: "minecraft:netherrack",
        energy: 120_000,
        fluid: LAVA,
        mb: 1000,
    },
    CrucibleRecipe {
        item: "minecraft:blaze_rod",
        energy: 20_000,
        fluid: LAVA,
        mb: 250,
    },
    CrucibleRecipe {
        item: "minecraft:cobblestone",
        energy: 320_000,
        fluid: LAVA,
        mb: 1000,
    },
    CrucibleRecipe {
        item: "minecraft:stone",
        energy: 320_000,
        fluid: LAVA,
        mb: 1000,
    },
    CrucibleRecipe {
        item: "minecraft:obsidian",
        energy: 320_000,
        fluid: LAVA,
        mb: 1000,
    },
    CrucibleRecipe {
        item: "minecraft:snowball",
        energy: 200,
        fluid: WATER,
        mb: 125,
    },
    CrucibleRecipe {
        item: "minecraft:snow",
        energy: 800,
        fluid: WATER,
        mb: 500,
    },
    CrucibleRecipe {
        item: "minecraft:ice",
        energy: 1600,
        fluid: WATER,
        mb: 1000,
    },
    CrucibleRecipe {
        item: "minecraft:redstone",
        energy: 8000,
        fluid: "thermal_rustpansion:redstone",
        mb: 100,
    },
    CrucibleRecipe {
        item: "minecraft:redstone_block",
        energy: 72_000,
        fluid: "thermal_rustpansion:redstone",
        mb: 900,
    },
    CrucibleRecipe {
        item: "minecraft:glowstone_dust",
        energy: 20_000,
        fluid: "thermal_rustpansion:glowstone",
        mb: 250,
    },
    CrucibleRecipe {
        item: "minecraft:glowstone",
        energy: 80_000,
        fluid: "thermal_rustpansion:glowstone",
        mb: 1000,
    },
    CrucibleRecipe {
        item: "minecraft:ender_pearl",
        energy: 20_000,
        fluid: "thermal_rustpansion:ender",
        mb: 250,
    },
    CrucibleRecipe {
        item: "thermal_rustpansion:pyrotheum_dust",
        energy: 8000,
        fluid: "thermal_rustpansion:pyrotheum",
        mb: 250,
    },
    CrucibleRecipe {
        item: "thermal_rustpansion:cryotheum_dust",
        energy: 8000,
        fluid: "thermal_rustpansion:cryotheum",
        mb: 250,
    },
    CrucibleRecipe {
        item: "thermal_rustpansion:aerotheum_dust",
        energy: 8000,
        fluid: "thermal_rustpansion:aerotheum",
        mb: 250,
    },
    CrucibleRecipe {
        item: "thermal_rustpansion:petrotheum_dust",
        energy: 8000,
        fluid: "thermal_rustpansion:petrotheum",
        mb: 250,
    },
    CrucibleRecipe {
        item: "thermal_rustpansion:coal_dust",
        energy: 8000,
        fluid: "thermal_rustpansion:coal",
        mb: 100,
    },
];

/// `TransposerManager` fill entry: `input` plus `mb` of `fluid` becomes `output`. A `reversible`
/// entry also extracts: `output` back to `input`, giving `mb` of `fluid` (`addTEFillRecipe`'s flag).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransposerRecipe {
    pub input: &'static str,
    pub output: &'static str,
    pub fluid: &'static str,
    pub mb: u32,
    pub energy: u64,
    pub reversible: bool,
    /// Max stack of `input`, used when an extraction puts it back.
    pub input_max: u32,
    /// Max stack of `output`.
    pub output_max: u32,
}

const BUCKET_MAX: u32 = 1;
const EMPTY_BUCKET_MAX: u32 = 16;

macro_rules! bucket_recipe {
    ($fluid:literal) => {
        TransposerRecipe {
            input: "minecraft:bucket",
            output: concat!("thermal_rustpansion:", $fluid, "_bucket"),
            fluid: concat!("thermal_rustpansion:", $fluid),
            mb: 1000,
            energy: 800,
            reversible: true,
            input_max: EMPTY_BUCKET_MAX,
            output_max: BUCKET_MAX,
        }
    };
}

/// `TransposerManager#addDefaultRecipes`, fill direction. The bucket entries (`addTEFillRecipe`
/// with `true`) also extract. Mossy stone brick is `minecraft:mossy_stone_bricks`.
pub const TRANSPOSER_RECIPES: &[TransposerRecipe] = &[
    TransposerRecipe {
        input: "thermal_rustpansion:frame_illuminator",
        output: "thermal_rustpansion:illuminator",
        fluid: "thermal_rustpansion:glowstone",
        mb: 500,
        energy: 2000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "thermal_rustpansion:plate_frame",
        output: "thermal_rustpansion:plate_signal",
        fluid: "thermal_rustpansion:redstone",
        mb: 1000,
        energy: 2000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "thermal_rustpansion:plate_frame",
        output: "thermal_rustpansion:plate_impulse",
        fluid: "thermal_rustpansion:glowstone",
        mb: 1000,
        energy: 2000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "thermal_rustpansion:plate_frame",
        output: "thermal_rustpansion:plate_translocate",
        fluid: "thermal_rustpansion:ender",
        mb: 1000,
        energy: 2000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "thermal_rustpansion:frame_cell_reinforced_empty",
        output: "thermal_rustpansion:frame_cell_reinforced_full",
        fluid: "thermal_rustpansion:redstone",
        mb: 4000,
        energy: 16_000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "thermal_rustpansion:frame_cell_resonant_empty",
        output: "thermal_rustpansion:frame_cell_resonant_full",
        fluid: "thermal_rustpansion:redstone",
        mb: 4000,
        energy: 16_000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "thermal_rustpansion:frame_tesseract_empty",
        output: "thermal_rustpansion:frame_tesseract_full",
        fluid: "thermal_rustpansion:ender",
        mb: 1000,
        energy: 16_000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "minecraft:cobblestone",
        output: "minecraft:mossy_cobblestone",
        fluid: WATER,
        mb: 250,
        energy: 8000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "minecraft:stone_bricks",
        output: "minecraft:mossy_stone_bricks",
        fluid: WATER,
        mb: 250,
        energy: 8000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "minecraft:sandstone",
        output: "minecraft:end_stone",
        fluid: "thermal_rustpansion:ender",
        mb: 250,
        energy: 8000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "minecraft:ice",
        output: "minecraft:packed_ice",
        fluid: "thermal_rustpansion:cryotheum",
        mb: 250,
        energy: 8000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "minecraft:snowball",
        output: "thermal_rustpansion:blizz_dust",
        fluid: "thermal_rustpansion:redstone",
        mb: 200,
        energy: 4000,
        reversible: false,
        input_max: 16,
        output_max: 64,
    },
    TransposerRecipe {
        input: "minecraft:sand",
        output: "thermal_rustpansion:blitz_dust",
        fluid: "thermal_rustpansion:redstone",
        mb: 200,
        energy: 4000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    TransposerRecipe {
        input: "thermal_rustpansion:obsidian_dust",
        output: "thermal_rustpansion:basalz_dust",
        fluid: "thermal_rustpansion:redstone",
        mb: 200,
        energy: 4000,
        reversible: false,
        input_max: 64,
        output_max: 64,
    },
    bucket_recipe!("redstone"),
    bucket_recipe!("glowstone"),
    bucket_recipe!("ender"),
    bucket_recipe!("pyrotheum"),
    bucket_recipe!("cryotheum"),
    bucket_recipe!("aerotheum"),
    bucket_recipe!("petrotheum"),
    bucket_recipe!("coal"),
];

/// `GlacialPrecipitator` arrays, indexed by the player's selection: `processItems`,
/// `processWater` and `processEnergy`. `max_stack` is the output item's stack limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrecipitatorRecipe {
    pub output: &'static str,
    pub count: u32,
    pub max_stack: u32,
    pub water_mb: u32,
    pub energy: u64,
}

pub const PRECIPITATOR_RECIPES: [PrecipitatorRecipe; 3] = [
    PrecipitatorRecipe {
        output: "minecraft:snowball",
        count: 4,
        max_stack: 16,
        water_mb: 500,
        energy: 800,
    },
    PrecipitatorRecipe {
        output: "minecraft:snow",
        count: 1,
        max_stack: 64,
        water_mb: 500,
        energy: 800,
    },
    PrecipitatorRecipe {
        output: "minecraft:ice",
        count: 1,
        max_stack: 64,
        water_mb: 1000,
        energy: 1600,
    },
];

/// `TileExtruder` arrays, indexed by selection (cobblestone, stone, obsidian). The lava and water
/// amounts are the `RecipeManagers.Extruder` config defaults; levels 1..=3 halve the water.
pub const EXTRUDER_OUTPUTS: [&str; 3] = [
    "minecraft:cobblestone",
    "minecraft:stone",
    "minecraft:obsidian",
];
pub const EXTRUDER_LAVA_MB: [u32; 3] = [0, 0, 1000];
/// `processWater[level][selection]`.
pub const EXTRUDER_WATER_MB: [[u32; 3]; 4] =
    [[0, 1000, 1000], [0, 500, 500], [0, 250, 250], [0, 125, 125]];
/// `processTime[level][selection]`, in ticks.
pub const EXTRUDER_TIME: [[u64; 3]; 4] = [[40, 80, 120], [40, 80, 60], [40, 80, 30], [40, 80, 15]];
/// Items per process, `[level][selection]`: each boost level gives more of each output.
pub const EXTRUDER_ITEMS: [[u32; 3]; 4] = [[1, 1, 1], [16, 8, 4], [32, 16, 8], [64, 32, 16]];

/// `ChargerManager#addDefaultRecipes` is empty; `#loadRecipes` adds one recipe, for Applied Energistics 2's
/// certus quartz. An input no loaded mod has never turns up, so the row waits for its mod.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ChargerRecipe {
    pub input: String,
    pub input_count: u32,
    pub output: String,
    pub output_count: u32,
    pub energy: u64,
}

static CHARGER_RECIPES: LazyLock<Vec<ChargerRecipe>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("recipes/charger.json"))
        .expect("the bundled charger recipes are valid")
});

fn crucible_recipe(item: &str) -> Option<&'static CrucibleRecipe> {
    CRUCIBLE_RECIPES.iter().find(|r| r.item == item)
}

/// `TEFlorbs#parseFlorbs`: an empty florb takes 1000 mB for 1600 RF. `fluid` is unused: the
/// fluid's heat picks the florb.
const fn florb_recipe(florb: &'static str) -> TransposerRecipe {
    TransposerRecipe {
        input: florb,
        output: florb,
        fluid: "",
        mb: carried::FLORB_MB,
        energy: 1600,
        reversible: false,
        input_max: 16,
        output_max: 16,
    }
}

const FLORB_RECIPES: &[TransposerRecipe] = &[
    florb_recipe(carried::FLORB),
    florb_recipe(carried::FLORB_MAGMATIC),
];

fn transposer_fill(item: &str, fluid: &str) -> Option<&'static TransposerRecipe> {
    if carried::is_florb(item) {
        let fits = carried::florb_of(carried::temperature_of(fluid));
        return FLORB_RECIPES
            .iter()
            .find(|r| r.input == item && item == fits);
    }
    TRANSPOSER_RECIPES
        .iter()
        .find(|r| r.input == item && r.fluid == fluid)
}

fn transposer_extract(item: &str) -> Option<&'static TransposerRecipe> {
    TRANSPOSER_RECIPES
        .iter()
        .find(|r| r.reversible && r.output == item)
}

fn charger_recipe(item: &str) -> Option<&'static ChargerRecipe> {
    CHARGER_RECIPES.iter().find(|r| r.input == item)
}

/// The RF rates of a `thermal_rustpansion:` item id, for the charger's slots.
fn rf_of_id(id: &str) -> Option<tool::Capacitor> {
    tool::rf_rates(id.strip_prefix("thermal_rustpansion:")?)
}

/// `TileTEBase.EnergyConfig.setParams`, plus the tier's capacity scaling from `onLevelChange`.
fn energy_config(kind: FluidKind, tier: Tier) -> EnergyConfig {
    let base = kind.spec().base_power;
    let (min, max, cap) = match kind {
        FluidKind::Crucible => (base / 10, base, (base * 1000).max(400_000)),
        FluidKind::Charger => (1, base, (base * 50).max(400_000)),
        _ => (base / 4, base, base * 1200),
    };
    let max_energy = cap * ENERGY_CAPACITY[tier.index()] / 2;
    let max_power_level = max_energy * 8 / 10;
    let energy_ramp = max_power_level.checked_div(max).unwrap_or(0);
    EnergyConfig {
        max_energy,
        max_power: max,
        min_power: min,
        max_power_level,
        min_power_level: min * energy_ramp,
        energy_ramp,
    }
}

fn output_fits(held: Option<&ItemStack>, id: &str, count: u32, max: u32) -> bool {
    match held {
        None => true,
        Some(s) => s.item_id == id && s.count + count <= max,
    }
}

/// The level 1 to 3 at the end of augment item `name` after `prefix`.
fn level_of(name: &str, prefix: &str) -> Option<usize> {
    name.strip_prefix(prefix)?
        .parse()
        .ok()
        .filter(|level| (1..=3).contains(level))
}

/// The general augments a fluid machine takes; each sets one flag.
const GENERAL: [&str; 4] = [
    "augment_general_auto_output",
    "augment_general_auto_input",
    "augment_general_reconfig_sides",
    "augment_general_redstone_control",
];

/// The item names of the augments a new machine starts with, the same as the item machines'.
fn default_names() -> Vec<&'static str> {
    augment::machine_defaults()
        .iter()
        .filter_map(augment::machine_item)
        .collect()
}

/// Whether `name` is a starting augment: a new machine has it, and a break or a take does not give it.
pub fn is_default(name: &str) -> bool {
    default_names().contains(&name)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FluidMachine {
    kind: FluidKind,
    tier: Tier,
    energy_config: EnergyConfig,
    pub energy: RfBuffer,
    pub inventory: Inventory,
    pub tanks: Vec<FluidTank>,
    pub sides: [usize; 6],
    /// Set by the installed augments: auto input and output, side reconfig, redstone control.
    #[serde(default)]
    pub flags: Flags,
    pub redstone: Redstone,
    /// Precipitator and Extruder: the output the player picked (`curSelection`).
    selection: u8,
    /// The selection the running process uses (`prevSelection`).
    prev_selection: u8,
    /// Transposer: the mode the player picked (`reverseFlag`); applied when idle, or at the finish.
    reverse_flag: bool,
    /// Transposer: the mode in use (`reverse`).
    reverse: bool,
    /// Extruder: the boost level from augments (`processLevel`).
    process_level: u8,
    /// Item ids (no namespace) of the augments installed, in the order they went in.
    #[serde(default)]
    pub installed: Vec<String>,
    /// The custom data a filled florb leaves with, set by the glue from the tank before each tick.
    #[serde(skip)]
    pub florb_extra: Option<String>,
    process_mod: u32,
    energy_mod: u32,
    /// What `process_rem` started at.
    process_total: i64,
    process_rem: i64,
    active: bool,
}

impl FluidMachine {
    pub fn new(kind: FluidKind, tier: Tier) -> Self {
        let spec = kind.spec();
        let energy_config = energy_config(kind, tier);
        let transfer = energy_config.max_power * ENERGY_TRANSFER[tier.index()];
        let mut machine = Self {
            kind,
            tier,
            energy_config,
            energy: RfBuffer::new(energy_config.max_energy, transfer, transfer),
            inventory: Inventory::new(spec.slot_count),
            tanks: spec
                .tanks_mb
                .iter()
                .map(|mb| FluidTank::new(mb * FLUID_CAPACITY[tier.index()]))
                .collect(),
            sides: spec.default_sides,
            redstone: Redstone::default(),
            flags: Flags::default(),
            selection: 0,
            prev_selection: 0,
            reverse_flag: false,
            reverse: false,
            process_level: 0,
            installed: Vec::new(),
            florb_extra: None,
            process_mod: 1,
            energy_mod: 1,
            process_total: 0,
            process_rem: 0,
            active: false,
        };
        for name in default_names() {
            // A new machine has every slot free and no duplicate: the defaults always fit.
            let _ = machine.install_augment(name);
        }
        machine
    }

    pub const fn kind(&self) -> FluidKind {
        self.kind
    }

    pub const fn tier(&self) -> Tier {
        self.tier
    }

    pub const fn is_active(&self) -> bool {
        self.active
    }

    pub fn spec(&self) -> &'static FluidSpec {
        self.kind.spec()
    }

    /// `selection`: the output the player picked (Precipitator, Extruder).
    pub const fn selection(&self) -> u8 {
        self.selection
    }

    /// `reverse`: the Transposer's mode in use (true is empty, which extracts).
    pub const fn reverse(&self) -> bool {
        self.reverse
    }

    /// `AUTO_TRANSFER[tier]`: items moved per auto transfer.
    pub fn auto_transfer(&self) -> u32 {
        AUTO_TRANSFER[self.tier.index()]
    }

    /// Whether `slot` takes `id` from a hand or a hopper: an input slot whose recipe lookup finds it.
    pub fn accepts_item(&self, slot: usize, id: &str) -> bool {
        if slot != 0 {
            return false;
        }
        match self.kind {
            FluidKind::Crucible => crucible_recipe(id).is_some(),
            FluidKind::Transposer if self.reverse => transposer_extract(id).is_some(),
            FluidKind::Transposer => self.tanks[0]
                .fluid_id()
                .is_some_and(|fluid| transposer_fill(id, fluid).is_some()),
            FluidKind::Charger => charger_recipe(id).is_some() || rf_of_id(id).is_some(),
            FluidKind::Precipitator | FluidKind::Extruder => false,
        }
    }

    /// The tank a fluid goes to, or `None` when the rules take it nowhere.
    pub fn tank_for(&self, fluid: &str) -> Option<usize> {
        match (self.kind, fluid) {
            (FluidKind::Extruder, LAVA) => Some(0),
            (FluidKind::Extruder, WATER) => Some(1),
            (FluidKind::Precipitator, WATER) => Some(0),
            (FluidKind::Precipitator | FluidKind::Extruder | FluidKind::Charger, _) => None,
            _ => Some(0),
        }
    }

    /// Whether the side's state takes fluid in (never in empty mode, for the Transposer).
    pub fn takes_fluid(&self, side: Direction) -> bool {
        self.spec().fluid_in.contains(&self.side(side))
            && !(self.kind == FluidKind::Transposer && self.reverse)
    }

    /// Whether the side's state gives fluid out (the Transposer only in empty mode).
    pub fn gives_fluid(&self, side: Direction) -> bool {
        self.spec().fluid_out.contains(&self.side(side))
            && !(self.kind == FluidKind::Transposer && !self.reverse)
    }

    /// Whether the side's state moves items into `slot`.
    pub fn may_insert(&self, side: Direction, slot: usize) -> bool {
        let state = &self.spec().sides[self.side(side)];
        state.insert && state.slots.contains(&slot)
    }

    /// Whether the side's state moves items out of `slot`.
    pub fn may_extract(&self, side: Direction, slot: usize) -> bool {
        let state = &self.spec().sides[self.side(side)];
        state.extract && state.slots.contains(&slot)
    }

    /// Precipitator and Extruder: pick the output. Takes effect on the next start while idle.
    pub fn set_selection(&mut self, selection: u8) -> bool {
        let is_selectable = matches!(self.kind, FluidKind::Precipitator | FluidKind::Extruder);
        if !is_selectable || selection > 2 {
            return false;
        }
        self.selection = selection;
        if !self.active {
            self.prev_selection = selection;
        }
        true
    }

    /// Transposer: `true` for empty mode (extract), `false` for fill mode.
    pub fn set_reverse(&mut self, reverse: bool) -> bool {
        if self.kind != FluidKind::Transposer {
            return false;
        }
        self.reverse_flag = reverse;
        true
    }

    /// Installs the augment item `name` (no namespace): a speed or extruder boost level, one level
    /// at a time, or the auto input.
    pub fn install_augment(&mut self, name: &str) -> Result<(), AugmentError> {
        let has = |id: String| self.installed.contains(&id);
        if let Some(level) = level_of(name, "augment_machine_speed_") {
            if level > self.tier.index() {
                return Err(AugmentError::TierTooLow);
            }
            if self.installed.iter().any(|id| id == name) {
                return Err(AugmentError::Duplicate);
            }
            if (1..level).any(|lower| !has(format!("augment_machine_speed_{lower}"))) {
                return Err(AugmentError::ChainBroken);
            }
            if self.installed.len() >= AUGMENT_SLOTS[self.tier.index()] {
                return Err(AugmentError::SlotsFull);
            }
            // The original refuses speed on an extruder that has a boost.
            if self.kind == FluidKind::Extruder && self.process_level > 0 {
                return Err(AugmentError::NoEffect);
            }
            self.installed.push(name.to_string());
            self.recompute();
            return Ok(());
        }
        if let Some(level) = level_of(name, "augment_machine_extruder_boost_") {
            if self.kind != FluidKind::Extruder {
                return Err(AugmentError::NoEffect);
            }
            if level > self.tier.index() {
                return Err(AugmentError::TierTooLow);
            }
            if self.installed.iter().any(|id| id == name) {
                return Err(AugmentError::Duplicate);
            }
            if (1..level).any(|lower| !has(format!("augment_machine_extruder_boost_{lower}"))) {
                return Err(AugmentError::ChainBroken);
            }
            if self.installed.len() >= AUGMENT_SLOTS[self.tier.index()] {
                return Err(AugmentError::SlotsFull);
            }
            // Refused while a speed augment is installed (`process_mod` above 1).
            if usize::from(self.process_level) + 1 != level || self.process_mod > 1 {
                return Err(AugmentError::NoEffect);
            }
            self.installed.push(name.to_string());
            self.recompute();
            return Ok(());
        }
        if GENERAL.contains(&name) {
            if self.installed.iter().any(|id| id == name) {
                return Err(AugmentError::Duplicate);
            }
            if self.installed.len() >= AUGMENT_SLOTS[self.tier.index()] {
                return Err(AugmentError::SlotsFull);
            }
            self.installed.push(name.to_string());
            self.recompute();
            return Ok(());
        }
        Err(AugmentError::NoEffect)
    }

    /// Takes out the last installed augment (so a level chain never breaks) and recomputes the
    /// rest. Returns its item name, None when there is none.
    pub fn remove_last_augment(&mut self) -> Option<String> {
        let removed = self.installed.pop()?;
        self.recompute();
        Some(removed)
    }

    /// Every effect from the base values and the installed augment names, in order; install and
    /// removal both end here, so they never differ.
    fn recompute(&mut self) {
        self.process_mod = 1;
        self.energy_mod = 1;
        self.process_level = 0;
        self.flags = Flags::default();
        for name in &self.installed {
            if let Some(level) = level_of(name, "augment_machine_speed_") {
                self.process_mod = SPEED_PROCESS_MOD[level];
                self.energy_mod = SPEED_ENERGY_MOD[level];
            } else if let Some(level) = level_of(name, "augment_machine_extruder_boost_") {
                self.process_level = level as u8;
            } else {
                match name.as_str() {
                    "augment_general_auto_output" => self.flags.auto_output = true,
                    "augment_general_auto_input" => self.flags.auto_input = true,
                    "augment_general_reconfig_sides" => self.flags.reconfig_sides = true,
                    "augment_general_redstone_control" => self.flags.redstone_control = true,
                    _ => {}
                }
            }
        }
        if !self.flags.redstone_control {
            self.redstone = Redstone::Disabled;
        }
    }

    pub fn side(&self, dir: Direction) -> usize {
        self.sides[dir as usize]
    }

    pub fn set_side(&mut self, dir: Direction, state: usize) -> bool {
        if state >= self.spec().sides.len() {
            return false;
        }
        self.sides[dir as usize] = state;
        true
    }

    /// Side cycling: the next state, wrapping at the side table's length.
    pub fn cycle_side(&mut self, dir: Direction) -> usize {
        let next = (self.sides[dir as usize] + 1) % self.spec().sides.len();
        self.sides[dir as usize] = next;
        next
    }

    /// `fill`: only the spec's fluid-in states take fluid, into the tank `tank_for` names.
    pub fn fill(&mut self, side: Direction, fluid: FluidStack, do_fill: bool) -> u32 {
        if !self.takes_fluid(side) {
            return 0;
        }
        let Some(tank) = self.tank_for(&fluid.fluid_id) else {
            return 0;
        };
        self.tanks[tank].fill(fluid, do_fill)
    }

    /// `drain`: only the spec's fluid-out states give fluid, from tank 0.
    pub fn drain(&mut self, side: Direction, max_mb: u32, do_drain: bool) -> Option<FluidStack> {
        if !self.gives_fluid(side) {
            return None;
        }
        self.tanks[0].drain(max_mb, do_drain)
    }

    /// `getScaledProgress`: `scale` times the share of the process done.
    pub fn progress_scaled(&self, scale: u32) -> u32 {
        if self.active && self.process_total > 0 && self.process_rem > 0 {
            (i64::from(scale) * (self.process_total - self.process_rem) / self.process_total) as u32
        } else {
            0
        }
    }

    /// One server tick, in the original's order. `start_check` is `timeCheckEighth`. Auto input and
    /// output (the hooks' job) run when this returns `Finished`.
    pub fn tick(&mut self, powered: bool, start_check: bool) -> Step {
        let allowed = self.redstone.allows(powered);
        if self.kind == FluidKind::Extruder {
            return self.tick_extruder(allowed, start_check);
        }
        // `handleModePacket`: an idle transposer switches at once.
        if !self.active {
            self.reverse = self.reverse_flag;
        }
        if self.active {
            if self.process_rem > 0 {
                let burn = self.burn() as i64;
                self.modify_energy(-(burn * i64::from(self.energy_mod)));
                self.process_rem -= burn * i64::from(self.process_mod);
            }
            if self.process_rem > 0 {
                return Step::Running;
            }
            if !self.process_finish() {
                self.active = false;
                self.process_rem = 0;
            }
            // Overshoot past zero is refunded, as `TileMachineBase` does.
            let refund =
                -self.process_rem * i64::from(self.energy_mod) / i64::from(self.process_mod);
            self.modify_energy(refund);
            if allowed && self.can_start() {
                self.process_start();
            } else {
                self.active = false;
            }
            Step::Finished
        } else if allowed && start_check && self.can_start() {
            self.process_start();
            // The original reads `calcEnergy` before `isActive` is set, so the start tick burns nothing.
            self.active = true;
            Step::Started
        } else {
            Step::Idle
        }
    }

    /// `TileExtruder.func_145845_h`: no RF per tick, only process time.
    fn tick_extruder(&mut self, allowed: bool, start_check: bool) -> Step {
        if self.active {
            if self.process_rem > 0 {
                self.process_rem -= i64::from(self.process_mod);
            }
            if self.process_rem > 0 {
                return Step::Running;
            }
            self.process_finish();
            self.process_rem = self.process_total;
            if allowed && self.can_start() {
                self.process_start();
            } else {
                self.active = false;
            }
            Step::Finished
        } else if allowed && start_check && self.can_start() {
            self.process_start();
            self.process_rem -= i64::from(self.process_mod);
            self.active = true;
            Step::Started
        } else {
            Step::Idle
        }
    }

    /// `calcEnergy`: RF burned this tick. Zero while idle.
    fn burn(&self) -> u64 {
        if !self.active {
            return 0;
        }
        if self.kind == FluidKind::Charger {
            self.charger_draw()
        } else {
            self.energy_config.burn_per_tick(self.energy.stored_rf)
        }
    }

    /// `TileCharger.calcEnergy` for the stored RF: below the ramp it draws the minimum.
    fn charger_draw(&self) -> u64 {
        let stored = self.energy.stored_rf;
        let cfg = &self.energy_config;
        if stored > cfg.max_power_level {
            cfg.max_power
        } else if stored < cfg.energy_ramp {
            cfg.min_power
        } else {
            stored.checked_div(cfg.energy_ramp).unwrap_or(0)
        }
    }

    /// TileCharger's item path, one tick: the working item (RF `stored`) takes RF from the buffer, up to
    /// `calcEnergy` and its receive rate. Returns its RF after, and whether it is full; None when slot 1
    /// holds no RF item.
    pub fn charge_working(&mut self, stored: u64) -> Option<(u64, bool)> {
        let cap = rf_of_id(&self.slot_item(1)?.item_id)?;
        let offer = self.charger_draw().min(self.energy.stored_rf);
        let take = tool::accepted(cap, stored, offer);
        self.modify_energy(-(take as i64));
        let now = stored + take;
        Some((now, now >= cap.capacity))
    }

    /// Moves the full working item to the empty output slot (`TileCharger.transferOutput`).
    pub fn empty_working(&mut self, full: bool) {
        if full && self.slot_item(2).is_none() {
            self.inventory.slots.swap(1, 2);
        }
    }

    /// Moves one RF item from the input slot into an empty working slot (`TileCharger.canStart`).
    pub fn feed_working(&mut self) {
        let Some(input) = self.slot_item(0) else {
            return;
        };
        if self.slot_item(1).is_some() || rf_of_id(&input.item_id).is_none() {
            return;
        }
        let mut one = input.clone();
        one.count = 1;
        self.take(0, 1);
        self.put(1, one);
    }

    fn modify_energy(&mut self, delta: i64) {
        let cap = i64::try_from(self.energy.capacity_rf).unwrap_or(i64::MAX);
        let next = i64::try_from(self.energy.stored_rf).unwrap_or(i64::MAX) + delta;
        self.energy.stored_rf = u64::try_from(next.clamp(0, cap)).unwrap_or(0);
    }

    fn slot_item(&self, slot: usize) -> Option<&ItemStack> {
        self.inventory.slots.get(slot)?.as_ref()
    }

    fn take(&mut self, slot: usize, count: u32) {
        let empty = match self.inventory.slots[slot].as_mut() {
            Some(s) => {
                s.count = s.count.saturating_sub(count);
                s.count == 0
            }
            None => false,
        };
        if empty {
            self.inventory.slots[slot] = None;
        }
    }

    fn put(&mut self, slot: usize, stack: ItemStack) {
        match self.inventory.slots[slot].as_mut() {
            Some(held) => held.count += stack.count,
            None => self.inventory.slots[slot] = Some(stack),
        }
    }

    /// Whether `tank` takes all `mb` of `fluid`.
    fn tank_accepts(&self, tank: usize, fluid: &str, mb: u32) -> bool {
        let mut probe = self.tanks[tank].clone();
        probe.fill(FluidStack::new(fluid, mb), false) == mb
    }

    /// The Transposer recipe for the item in `slot`: fill mode matches the tank's fluid,
    /// empty mode the extraction table.
    fn transposer_recipe(&self, slot: usize) -> Option<&'static TransposerRecipe> {
        let item = self.slot_item(slot)?;
        if self.reverse {
            transposer_extract(&item.item_id)
        } else {
            self.tanks[0]
                .fluid_id()
                .and_then(|fluid| transposer_fill(&item.item_id, fluid))
        }
    }

    fn can_start(&self) -> bool {
        match self.kind {
            FluidKind::Crucible => {
                let Some(input) = self.slot_item(0) else {
                    return false;
                };
                let Some(r) = crucible_recipe(&input.item_id) else {
                    return false;
                };
                let needed = r.energy * u64::from(self.energy_mod) / u64::from(self.process_mod);
                self.energy.stored_rf >= needed && self.tank_accepts(0, r.fluid, r.mb)
            }
            FluidKind::Transposer => {
                let Some(input) = self.slot_item(0) else {
                    return false;
                };
                let Some(r) = self.transposer_recipe(0) else {
                    return false;
                };
                let tank_ok = if self.reverse {
                    self.tank_accepts(0, r.fluid, r.mb)
                } else {
                    self.tanks[0].amount_mb() >= r.mb
                };
                let (out, out_max) = if self.reverse {
                    (r.input, r.input_max)
                } else {
                    (r.output, r.output_max)
                };
                input.count >= 1
                    && self.energy.stored_rf >= r.energy
                    && tank_ok
                    && output_fits(self.slot_item(2), out, 1, out_max)
                    // Only an empty florb fills, and it never joins florbs of another fluid.
                    && (!carried::is_florb(out)
                        || input.extra.is_none()
                            && self.florb_extra.is_some()
                            && self.slot_item(2).is_none_or(|s| s.extra == self.florb_extra))
            }
            FluidKind::Precipitator => {
                let r = &PRECIPITATOR_RECIPES[usize::from(self.selection)];
                let prev_max = PRECIPITATOR_RECIPES[usize::from(self.prev_selection)].max_stack;
                self.energy.stored_rf >= r.energy
                    && self.tanks[0].amount_mb() >= r.water_mb
                    && output_fits(self.slot_item(0), r.output, r.count, prev_max)
            }
            FluidKind::Extruder => {
                let sel = usize::from(self.selection);
                let lvl = usize::from(self.process_level);
                let lava = EXTRUDER_LAVA_MB[sel].max(125);
                let water = EXTRUDER_WATER_MB[lvl][sel].max(125);
                self.tanks[0].amount_mb() >= lava
                    && self.tanks[1].amount_mb() >= water
                    && match self.slot_item(0) {
                        None => true,
                        Some(s) => {
                            s.item_id == EXTRUDER_OUTPUTS[sel] && s.count != s.max_stack_size
                        }
                    }
            }
            FluidKind::Charger => {
                let Some(input) = self.slot_item(0) else {
                    return false;
                };
                let Some(r) = charger_recipe(&input.item_id) else {
                    return false;
                };
                let out_max = ItemStack::new(&*r.output, 1).max_stack_size;
                input.count >= r.input_count
                    && self.energy.stored_rf >= r.energy
                    && output_fits(self.slot_item(2), &r.output, r.output_count, out_max)
            }
        }
    }

    /// Start the process: the recipe's energy becomes the process length; items move into the
    /// processing slot where the original does that.
    fn process_start(&mut self) {
        let total = match self.kind {
            FluidKind::Crucible => self
                .slot_item(0)
                .and_then(|s| crucible_recipe(&s.item_id))
                .map_or(0, |r| r.energy),
            FluidKind::Transposer => {
                let Some(r) = self.transposer_recipe(0) else {
                    return;
                };
                if let Some(mut moved) = self.slot_item(0).cloned() {
                    moved.count = 1;
                    self.take(0, 1);
                    self.inventory.slots[1] = Some(moved);
                }
                r.energy
            }
            FluidKind::Precipitator => {
                self.prev_selection = self.selection;
                PRECIPITATOR_RECIPES[usize::from(self.selection)].energy
            }
            FluidKind::Extruder => {
                self.prev_selection = self.selection;
                EXTRUDER_TIME[usize::from(self.process_level)][usize::from(self.selection)]
            }
            FluidKind::Charger => {
                let Some(r) = self.slot_item(0).and_then(|s| charger_recipe(&s.item_id)) else {
                    return;
                };
                if let Some(mut moved) = self.slot_item(0).cloned() {
                    moved.count = r.input_count;
                    self.take(0, r.input_count);
                    self.inventory.slots[1] = Some(moved);
                }
                r.energy
            }
        };
        self.process_total = total as i64;
        self.process_rem = self.process_total;
    }

    /// Finish the process. `false` when the recipe is gone (the original's "no recipe" branch).
    fn process_finish(&mut self) -> bool {
        match self.kind {
            FluidKind::Crucible => {
                let Some(r) = self.slot_item(0).and_then(|s| crucible_recipe(&s.item_id)) else {
                    return false;
                };
                self.tanks[0].fill(FluidStack::new(r.fluid, r.mb), true);
                self.take(0, 1);
                true
            }
            FluidKind::Transposer => {
                let Some(r) = self.transposer_recipe(1) else {
                    return false;
                };
                if self.reverse {
                    self.put(2, ItemStack::new(r.input, 1).with_max_stack(r.input_max));
                    self.tanks[0].fill(FluidStack::new(r.fluid, r.mb), true);
                } else {
                    let mut out = ItemStack::new(r.output, 1).with_max_stack(r.output_max);
                    if carried::is_florb(r.output) {
                        out.extra.clone_from(&self.florb_extra);
                    }
                    self.put(2, out);
                    self.tanks[0].drain(r.mb, true);
                }
                self.inventory.slots[1] = None;
                self.reverse = self.reverse_flag;
                true
            }
            FluidKind::Precipitator => {
                let prev = usize::from(self.prev_selection);
                let r = &PRECIPITATOR_RECIPES[prev];
                self.put(
                    0,
                    ItemStack::new(r.output, r.count).with_max_stack(r.max_stack),
                );
                self.tanks[0].drain(r.water_mb, true);
                self.prev_selection = self.selection;
                true
            }
            FluidKind::Extruder => {
                let prev = usize::from(self.prev_selection);
                let lvl = usize::from(self.process_level);
                let out = EXTRUDER_OUTPUTS[prev];
                let lava = EXTRUDER_LAVA_MB[prev];
                let water = EXTRUDER_WATER_MB[lvl][prev];
                let room = match self.slot_item(0) {
                    None => ItemStack::new(out, 1).max_stack_size,
                    Some(s) => ItemStack::new(out, 1)
                        .max_stack_size
                        .saturating_sub(s.count),
                };
                let n = EXTRUDER_ITEMS[lvl][prev]
                    .min(self.tanks[0].amount_mb() / lava.max(1))
                    .min(self.tanks[1].amount_mb() / water.max(1))
                    .min(room);
                if n > 0 {
                    self.put(0, ItemStack::new(out, n));
                }
                self.tanks[0].drain(lava * n, true);
                self.tanks[1].drain(water * n, true);
                self.prev_selection = self.selection;
                true
            }
            FluidKind::Charger => {
                let Some(r) = self.slot_item(1).and_then(|s| charger_recipe(&s.item_id)) else {
                    return false;
                };
                self.put(2, ItemStack::new(&*r.output, r.output_count));
                self.inventory.slots[1] = None;
                true
            }
        }
    }
}

/// The fluids the screens can show, sorted: a fluid's code is its place here plus one (0 is none).
fn screen_fluids() -> Vec<&'static str> {
    let mut all = vec![WATER, LAVA];
    all.extend(CRUCIBLE_RECIPES.iter().map(|r| r.fluid));
    all.extend(TRANSPOSER_RECIPES.iter().map(|r| r.fluid));
    all.sort_unstable();
    all.dedup();
    all
}

/// The screen code of `fluid`; 0 when no screen shows it.
pub fn fluid_code(fluid: &str) -> i32 {
    screen_fluids()
        .iter()
        .position(|&name| name == fluid)
        .map_or(0, |index| index as i32 + 1)
}

/// The fluid a screen code names.
pub fn fluid_name(code: i32) -> Option<&'static str> {
    usize::try_from(code - 1)
        .ok()
        .and_then(|index| screen_fluids().get(index).copied())
}
