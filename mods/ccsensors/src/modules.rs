//! The 11 sensor modules as data: their names, their probes, what each looks for and the keys it
//! gives. `reading` walks this table; a new module is one more row.

use crate::sensor::SENSOR_ID;

/// What has to be there for a module to work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    Nothing,
    /// The mod with this id.
    Mod(&'static str),
    /// No port has its machines, or a person has yet to decide (spec Q6 Forestry, Q8 Magic).
    Never,
}

/// What a probe looks for around the sensor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// One made-up target of this name at the sensor's own place.
    Here(&'static str),
    AnyBlock,
    Containers,
    Blocks(&'static [&'static str]),
    /// Everything in the box, with no filter by probe.
    Entities,
}

/// What a probe says of its targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// Name, type and place of the first target.
    Info,
    /// The keys, as `World::values` answers them.
    Values,
    /// The sensor's own surroundings: as `Values`, but a program cannot choose the keys.
    AllValues,
    SlotCounts,
    Slots,
    /// The slots of a reactor by column and row.
    ReactorSlots,
    Living,
    Players,
    Animals,
}

#[derive(Clone, Copy, Debug)]
pub struct Probe {
    pub name: &'static str,
    pub look: Look,
    pub says: Says,
    /// In the order they are given.
    pub keys: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct Module {
    pub full_name: &'static str,
    pub short_name: &'static str,
    pub needs: Needs,
    /// How far it looks until a program says otherwise.
    pub range: i32,
    /// The names of `probes`.
    pub names: &'static [&'static str],
    pub probes: &'static [Probe],
}

/// The module of a sensor card, 1 to 11.
pub fn module(number: u8) -> Option<&'static Module> {
    MODULES.get(usize::from(number).checked_sub(1)?)
}

impl Probe {
    /// What it looks for, as `targetsByProbe` tells it: block ids, or a word where there is no id.
    pub fn target_ids(&self) -> String {
        match (self.look, self.says) {
            (Look::Here(_), _) => SENSOR_ID.to_owned(),
            (Look::Blocks(ids), _) => ids.join(","),
            (Look::Containers, _) => "container".to_owned(),
            (Look::Entities, Says::Living) => "entity".to_owned(),
            (Look::Entities, Says::Players) => "player".to_owned(),
            (Look::Entities, Says::Animals) => "animal".to_owned(),
            (Look::AnyBlock | Look::Entities, _) => String::new(),
        }
    }
}

const fn names<const N: usize>(probes: &[Probe; N]) -> [&'static str; N] {
    let mut names = [""; N];
    let mut at = 0;
    while at < N {
        names[at] = probes[at].name;
        at += 1;
    }
    names
}

const fn target_info(look: Look) -> Probe {
    Probe {
        name: "TargetInfo",
        look,
        says: Says::Info,
        keys: &["name", "type", "xCoord", "yCoord", "zCoord"],
    }
}

const fn machine(
    name: &'static str,
    blocks: &'static [&'static str],
    keys: &'static [&'static str],
) -> Probe {
    Probe {
        name,
        look: Look::Blocks(blocks),
        says: Says::Values,
        keys,
    }
}

const fn here(name: &'static str, target: &'static str, keys: &'static [&'static str]) -> Probe {
    Probe {
        name,
        look: Look::Here(target),
        says: Says::AllValues,
        keys,
    }
}

/// A probe of a module that never works, kept for its name.
const fn dead(name: &'static str) -> Probe {
    machine(name, &[], &[])
}

static WORLD: [Probe; 3] = [
    here(
        "WorldProbe",
        "World",
        &["SeaLevel", "AnimalCount", "MobCount", "PlayerCount"],
    ),
    here(
        "AreaProbe",
        "Area",
        &[
            "LightLevel",
            "RainStrength",
            "isRaining",
            "isDaytime",
            "isThunderStorm",
            "SensorHeight",
        ],
    ),
    here(
        "BiomeProbe",
        "Biome",
        &[
            "BiomeName",
            "BiomeTemperature",
            "BiomeRainfall",
            "hasSnow",
            "CreatureSpawnChance",
            "isHighHumidity",
        ],
    ),
];

static INVENTORY: [Probe; 3] = [
    target_info(Look::Containers),
    Probe {
        name: "InventoryInfo",
        look: Look::Containers,
        says: Says::SlotCounts,
        keys: &["EmptySlots", "UsedSlots", "Size", "TotalItems"],
    },
    Probe {
        name: "InventoryContent",
        look: Look::Containers,
        says: Says::Slots,
        keys: &[],
    },
];

static BUILDCRAFT: [Probe; 11] = [
    target_info(Look::AnyBlock),
    machine(
        "CombustionEngine",
        &["buildrust:engine_iron"],
        &[
            "isRedstonePowered",
            "lastPower",
            "engine.energy",
            "engine.maxEnergy",
            "engine.maxEnergyExtracted",
            "engine.heat",
            "engine.MAX_HEAT",
            "engine.energyStage",
            "engine.penatlyCooling",
            "engine.liquidQty",
            "engine.MAX_LIQUID",
            "engine.liquidId",
            "engine.coolantQty",
            "engine.COOLANT_THRESHOLD",
            "engine.coolantId",
            "engine.burnTime",
            "totalBurnTime",
        ],
    ),
    machine(
        "SteamEngine",
        &["buildrust:engine_stone"],
        &[
            "isRedstonePowered",
            "lastPower",
            "engine.energy",
            "engine.maxEnergy",
            "engine.maxEnergyExtracted",
            "engine.energyStage",
            "engine.progress",
            "engine.burnTime",
            "engine.totalBurnTime",
        ],
    ),
    machine(
        "RedstoneEngine",
        &["buildrust:engine_wood"],
        &[
            "isRedstonePowered",
            "lastPower",
            "engine.energy",
            "engine.maxEnergy",
            "engine.maxEnergyExtracted",
            "engine.energyStage",
            "engine.progress",
        ],
    ),
    machine(
        "Quarry",
        &["buildrust:quarry"],
        &[
            "speed",
            "headPosX",
            "headPosY",
            "headPosZ",
            "MAX_ENERGY",
            "inProcess",
        ],
    ),
    machine(
        "MiningWell",
        &["buildrust:mining_well"],
        &["speed", "MAX_ENERGY", "inProcess"],
    ),
    machine(
        "Refinery",
        &["buildrust:refinery"],
        &["LIQUID_PER_SLOT", "liquidId", "quantity", "isActive"],
    ),
    machine(
        "LiquidTank",
        &["buildrust:tank"],
        &["stored", "liquidId", "tankcapacity"],
    ),
    machine(
        "Filler",
        &["buildrust:filler"],
        &["currentPatternId", "done"],
    ),
    machine(
        "Builder",
        &["buildrust:builder"],
        &[
            "done",
            "builderRobot.wait",
            "builderRobot.destX",
            "builderRobot.destY",
            "builderRobot.destZ",
            "bluePrintBuilder.bluePrint.name",
            "bluePrintBuilder.bluePrint.author",
            "bluePrintBuilder.bluePrint.version",
        ],
    ),
    machine("Pump", &["buildrust:pump"], &["tubeY", "aimY", "liquidId"]),
];

static INDUSTRIALCRAFT: [Probe; 5] = [
    target_info(Look::AnyBlock),
    machine(
        "Reactor",
        REACTOR,
        &[
            "heat",
            "maxheat",
            "output",
            "lastOutput",
            "addedToEnergyNet",
            REACTOR_SIZE,
        ],
    ),
    machine(
        "EUStorage",
        &[
            "inrustrialcraft_2:batbox",
            "inrustrialcraft_2:mfe",
            "inrustrialcraft_2:mfsu",
        ],
        &[
            "tier",
            "maxStorage",
            "energy",
            "output",
            "redstoneMode",
            "addedToEnergyNet",
        ],
    ),
    // For an add-on no pack has: it finds nothing.
    dead("WirelessEUStorage"),
    Probe {
        name: "ReactorContent",
        look: Look::Blocks(REACTOR),
        says: Says::ReactorSlots,
        keys: &[],
    },
];

const REACTOR: &[&str] = &["inrustrialcraft_2:nuclear_reactor"];

/// How many chambers stand around a reactor, 0 to 6; `reading` needs it for the columns.
pub(crate) const REACTOR_SIZE: &str = "size";

static REDPOWER: [Probe; 8] = [
    target_info(Look::AnyBlock),
    machine(
        "BatteryBox",
        &["rustpower_2:battery_box"],
        &["Charge", "Storage", "ConMask", "Powered"],
    ),
    machine(
        "Furnace",
        &[
            "rustpower_2:alloy_furnace",
            "rustpower_2:blulectric_furnace",
            "rustpower_2:blulectric_alloy_furnace",
        ],
        &["cooktime", "Active", "burntime", "totalburn"],
    ),
    machine(
        "DiskDrive",
        &["rustpower_2:disk_drive"],
        &["hasDisk", "Active", "accessTime", "sector"],
    ),
    machine(
        "Monitor",
        &["rustpower_2:display"],
        &["cursX", "cursY", "cursMode", "kbpos"],
    ),
    machine(
        "CPU",
        &["rustpower_2:cpu"],
        &["isRunning", "sliceCycles", "totalMemory"],
    ),
    machine("IOX", &["rustpower_2:io_expander"], &["WBuf", "RBuf"]),
    machine(
        "FrameMotor",
        &["rustpower_2:frame_motor"],
        &[
            "MoveDir", "MovePos", "Powered", "Active", "Charged", "LinkSize",
        ],
    ),
];

// The original's `player`, an object as text, is left out, and `scaledEnergy` is given once.
static EQUIVALENT_EXCHANGE: [Probe; 5] = [
    // Without the relays, as in the original (spec Q10).
    target_info(Look::Blocks(&[
        "equivalent_rust_2:energy_collector_mk1",
        "equivalent_rust_2:energy_collector_mk2",
        "equivalent_rust_2:energy_collector_mk3",
        "equivalent_rust_2:red_matter_furnace",
        "equivalent_rust_2:dark_matter_furnace",
        "equivalent_rust_2:energy_condenser",
    ])),
    machine(
        "Collector",
        &[
            "equivalent_rust_2:energy_collector_mk1",
            "equivalent_rust_2:energy_collector_mk2",
            "equivalent_rust_2:energy_collector_mk3",
        ],
        &[
            "woftFactor",
            "accumulate",
            "currentSunStatus",
            "collectorSunTime",
            "currentFuelProgress",
            "isUsingPower",
            "pullingPower",
            "kleinProgressScaled",
            "kleinPoints",
        ],
    ),
    machine(
        "Furnace",
        &[
            "equivalent_rust_2:red_matter_furnace",
            "equivalent_rust_2:dark_matter_furnace",
        ],
        &[
            "woftFactor",
            "pullingPower",
            "furnaceBurnTime",
            "currentItemBurnTime",
            "furnaceCookTime",
        ],
    ),
    machine(
        "AntiMatterRelay",
        &[
            "equivalent_rust_2:antimatter_relay_mk1",
            "equivalent_rust_2:antimatter_relay_mk2",
            "equivalent_rust_2:antimatter_relay_mk3",
        ],
        &[
            "pullingPower",
            "relayEnergyScaled",
            "klein",
            "accumulate",
            "woftFactor",
            "in",
            "isSending",
            "burnTimeRemainingScaled",
            "cookProgressScaled",
        ],
    ),
    machine(
        "Condenser",
        &["equivalent_rust_2:energy_condenser"],
        &[
            "scaledEnergy",
            "eternalDensity",
            "condenseOn",
            "initialized",
            "displayEnergy",
            "currentItemProgress",
            "attractionOn",
            "pullingPower",
        ],
    ),
];

static PROXIMITY: [Probe; 4] = [
    target_info(Look::Entities),
    Probe {
        name: "LivingEntities",
        look: Look::Entities,
        says: Says::Living,
        keys: &[
            "name",
            "level",
            "type",
            "health",
            "maxhealth",
            "distance",
            "id",
        ],
    },
    Probe {
        name: "Players",
        look: Look::Entities,
        says: Says::Players,
        keys: &[
            "name",
            "level",
            "type",
            "health",
            "maxhealth",
            "distance",
            "id",
            "ArmorValue",
            "heldItem",
        ],
    },
    Probe {
        name: "Animals",
        look: Look::Entities,
        says: Says::Animals,
        keys: &["type", "name"],
    },
];

static FORESTRY: [Probe; 8] = [
    target_info(Look::AnyBlock),
    dead("EngineCopper"),
    dead("EngineTin"),
    dead("EngineBronze"),
    dead("Planter"),
    dead("Harvester"),
    dead("Carpenter"),
    dead("Fermenter"),
];

static POWER_SYSTEMS: [Probe; 10] = [
    target_info(Look::Blocks(&[])),
    dead("FusionGenerator"),
    dead("PoweredFurnace"),
    dead("SolarCollector"),
    dead("SolarReflector"),
    dead("EnergyStore"),
    dead("EnergyDirector"),
    dead("Extractor"),
    dead("Magmafier"),
    dead("Grinder"),
];

static THAUMCRAFT: [Probe; 17] = [
    target_info(Look::AnyBlock),
    dead("Filter"),
    dead("ConduitValve"),
    dead("Crucible"),
    dead("Purifier"),
    dead("Generator"),
    dead("ArcaneFurnace"),
    dead("Crystalizer"),
    dead("Bore"),
    dead("DarkInfuser"),
    dead("Infuser"),
    dead("Researcher"),
    dead("Enchanter"),
    dead("DarknessGenenerator"),
    dead("Condenser"),
    dead("Duplicator"),
    dead("Repairer"),
];

static MAGIC: [Probe; 1] = [here("magic", "magic", &["magic"])];

/// By card number, from 1.
static MODULES: [Module; 11] = [
    Module {
        full_name: "World SensorModule",
        short_name: "World",
        needs: Needs::Nothing,
        range: 0,
        names: &names(&WORLD),
        probes: &WORLD,
    },
    Module {
        full_name: "Inventory SensorModule",
        short_name: "INV",
        needs: Needs::Nothing,
        range: 2,
        names: &names(&INVENTORY),
        probes: &INVENTORY,
    },
    Module {
        full_name: "BuildCraft SensorModule",
        short_name: "BC",
        needs: Needs::Mod("buildrust"),
        range: 2,
        names: &names(&BUILDCRAFT),
        probes: &BUILDCRAFT,
    },
    Module {
        full_name: "IndustrialCraft2 SensorModule",
        short_name: "IC2",
        needs: Needs::Mod("inrustrialcraft_2"),
        range: 10,
        names: &names(&INDUSTRIALCRAFT),
        probes: &INDUSTRIALCRAFT,
    },
    Module {
        full_name: "Forestry SensorModule",
        short_name: "Forestry",
        needs: Needs::Never,
        range: 2,
        names: &names(&FORESTRY),
        probes: &FORESTRY,
    },
    Module {
        full_name: "RedPower2 SensorModule",
        short_name: "RP2",
        needs: Needs::Mod("rustpower_2"),
        range: 2,
        names: &names(&REDPOWER),
        probes: &REDPOWER,
    },
    Module {
        full_name: "EquivalentExchange SensorModule",
        short_name: "EE",
        needs: Needs::Mod("equivalent_rust_2"),
        range: 2,
        names: &names(&EQUIVALENT_EXCHANGE),
        probes: &EQUIVALENT_EXCHANGE,
    },
    Module {
        full_name: "Advanced Power Systems SensorModule",
        short_name: "APS",
        needs: Needs::Never,
        range: 2,
        names: &names(&POWER_SYSTEMS),
        probes: &POWER_SYSTEMS,
    },
    Module {
        full_name: "Thaumcraft2 SensorModule",
        short_name: "TC2",
        needs: Needs::Never,
        range: 2,
        names: &names(&THAUMCRAFT),
        probes: &THAUMCRAFT,
    },
    Module {
        full_name: "Proximity SensorModule",
        short_name: "Prox",
        needs: Needs::Nothing,
        range: 10,
        names: &names(&PROXIMITY),
        probes: &PROXIMITY,
    },
    Module {
        full_name: "Reflect SensorModule",
        short_name: "Reflect",
        needs: Needs::Never,
        range: 0,
        names: &names(&MAGIC),
        probes: &MAGIC,
    },
];
