//! What the machine cards read from other mods' blocks: BuildCraft, IndustrialCraft 2, RedPower 2
//! and Equivalent Exchange 2, by the names their ports save their values under. Read only.
//!
//! shortcut: the names are those ports' own, so a rename there empties a reading; ask the machine
//! itself once `rekkit_hooks` has a `readings` capability. A value no port saves is `Nil`: the
//! speed of quarry and well, whether the well digs, the builder's robot, its blueprint's author
//! and version, the reactor's `lastOutput` and `maxheat` (Q10), the battery's wires and signal,
//! all of the frame motor but its signal, and what the EE machines only show.

use mod_api::*;
use rekkit_hooks::{Game, bridge, machine, power};
use sensors::calls::Value;
use std::collections::HashMap;

/// The heat at which a combustion engine blows up.
const MAX_HEAT: i32 = 100_000;
/// The heat from which it takes coolant.
const COOLANT_THRESHOLD: i32 = 49_000;
/// What each tank of a combustion engine holds, in mB.
const ENGINE_TANK: i32 = 10_000;
/// What each tank of a refinery holds, in mB.
const REFINERY_TANK: i32 = 4_000;
/// What a tank block holds, in mB.
const TANK: i32 = 16_000;
/// The memory of a processor, and of each module behind it, in bytes.
const MEMORY: i32 = 8_192;
/// The most modules a processor reaches.
const MODULES: i32 = 7;
/// A battery box's charge is this many times its voltage.
const CHARGE_PER_VOLT: f64 = 4.0;
/// The original's charge counts tenths of a volt.
const TENTHS: f64 = 10.0;

/// The storage blocks' settings, in the order of the original's numbers.
const REDSTONE_MODES: [&str; 6] = [
    "Nothing",
    "EmitIfFull",
    "EmitIfPartial",
    "EmitIfEmpty",
    "NoOutput",
    "NoOutputUnlessFull",
];
/// The filler's patterns, numbered from 1; 0 is none.
const PATTERNS: [&str; 6] = [
    "FillAll",
    "Flattener",
    "Remover",
    "FillWalls",
    "FillPyramid",
    "FillStairs",
];

/// One value for each of `keys` of the machine `id` at `place`, `Nil` for what it does not tell.
pub fn values(game: &mut Game<'_>, id: &str, place: [i32; 3], keys: &[&str]) -> Vec<Value> {
    let machine = Machine::read(game, place);
    keys.iter()
        .map(|key| {
            machine
                .as_ref()
                .and_then(|machine| machine.value(game, id, key))
                .unwrap_or(Value::Nil)
        })
        .collect()
}

/// A machine's saved data.
struct Machine {
    place: [i32; 3],
    nbt: Compound,
    /// The plain entries of `nbt`, as text.
    texts: HashMap<String, String>,
    /// None in a machine that has not saved yet.
    state: Option<::serde_json::Value>,
}

impl Machine {
    fn read(game: &Game<'_>, place: [i32; 3]) -> Option<Self> {
        if !game.is_loaded(place) {
            return None;
        }
        let nbt = game
            .host
            .block_entity(game.level, place)?
            .data(&*game.host)?;
        Some(Self {
            place,
            texts: bridge::nbt(&nbt),
            state: machine::load(&nbt),
            nbt,
        })
    }

    fn value(&self, game: &mut Game<'_>, id: &str, key: &str) -> Option<Value> {
        let (owner, block) = id.split_once(':')?;
        match owner {
            "buildrust" => self.buildcraft(game, block, key),
            "inrustrialcraft_2" => self.industrialcraft(game, block, key),
            "rustpower_2" => self.redpower(game, block, key),
            "equivalent_rust_2" => self.equivalent_exchange(block, key),
            _ => None,
        }
    }

    fn buildcraft(&self, game: &mut Game<'_>, block: &str, key: &str) -> Option<Value> {
        Some(match (block, key) {
            ("engine_wood" | "engine_stone" | "engine_iron", _) => {
                return self.engine(game, block, key);
            }
            ("quarry", "headPosX") => self.head(0)?,
            ("quarry", "headPosY") => self.head(1)?,
            ("quarry", "headPosZ") => self.head(2)?,
            ("quarry", "inProcess") => self.flag("in_process")?,
            ("quarry" | "mining_well", "MAX_ENERGY") => {
                let side = Some(Direction::Up);
                let power = game
                    .level
                    .capability(game.host, &power::MJ, self.place, side)?;
                power.store(game.host).capacity.into()
            }
            ("refinery", "LIQUID_PER_SLOT") => REFINERY_TANK.into(),
            // The original asks the refinery itself for `liquidId` and `quantity`, which only its
            // tanks have, so it never gives either.
            ("refinery", "isActive") => {
                let speed = self.state.as_ref()?.get("animation_speed")?.as_f64()?;
                (speed > 1.0).into()
            }
            ("tank", "stored") => self.amount(0),
            ("tank" | "pump", "liquidId") => self.liquid(0)?,
            ("tank", "tankcapacity") => TANK.into(),
            ("filler", "currentPatternId") => {
                let number = self.name("pattern").map_or(Some(0), |pattern| {
                    Some(PATTERNS.iter().position(|name| *name == pattern)? + 1)
                })?;
                (number as i32).into()
            }
            ("filler" | "builder", "done") => self.flag("done")?,
            ("builder", "bluePrintBuilder.bluePrint.name") => {
                let blueprint = game.item_slot(self.place, 0)?;
                bridge::custom_data(&blueprint).remove("BptName")?.into()
            }
            ("pump", "tubeY") => self.state.as_ref()?.get("tube")?.as_f64()?.into(),
            ("pump", "aimY") => self.state.as_ref()?.get("aim_y")?.as_f64()?.into(),
            _ => return None,
        })
    }

    fn engine(&self, game: &Game<'_>, block: &str, key: &str) -> Option<Value> {
        // MJ: what it stores, and the most it gives at a stroke.
        let (capacity, stroke) = match block {
            "engine_wood" => (1_000, 1),
            "engine_stone" => (10_000, 100),
            _ => (100_000, 500),
        };
        Some(match key {
            "isRedstonePowered" => (game.native_neighbor_signal(self.place) > 0).into(),
            "lastPower" => self.number("output")?,
            "engine.energy" => self.number("energy")?,
            "engine.maxEnergy" => capacity.into(),
            "engine.maxEnergyExtracted" => stroke.into(),
            "engine.energyStage" => match &*game.native_block_property(self.place, "stage")? {
                "blue" => "Blue",
                "green" => "Green",
                "yellow" => "Yellow",
                "red" => "Red",
                _ => return None,
            }
            .into(),
            "engine.progress" => self.number("progress")?,
            "engine.burnTime" => self.number("burn_time")?,
            "engine.totalBurnTime" => self.number("total_burn_time")?,
            "engine.heat" => self.number("heat")?,
            "engine.MAX_HEAT" => MAX_HEAT.into(),
            "engine.penatlyCooling" => self.number("penalty")?,
            "engine.liquidQty" => self.amount(0),
            "engine.MAX_LIQUID" => ENGINE_TANK.into(),
            "engine.liquidId" => self.liquid(0)?,
            "engine.coolantQty" => self.amount(1),
            "engine.COOLANT_THRESHOLD" => COOLANT_THRESHOLD.into(),
            "engine.coolantId" => self.liquid(1)?,
            // The ticks a bucket burns, divided by 1000.
            "totalBurnTime" => match self.tank(0).fluid_id() {
                Some("minecraft:lava" | "buildrust:oil") => 20,
                Some("buildrust:fuel") => 100,
                _ => 0,
            }
            .into(),
            _ => return None,
        })
    }

    fn industrialcraft(&self, game: &Game<'_>, block: &str, key: &str) -> Option<Value> {
        if key == "addedToEnergyNet" {
            return Some(true.into());
        }
        if block == "nuclear_reactor" {
            return match key {
                "heat" | "output" => self.number(key),
                "size" => Some(chambers(game, self.place).into()),
                _ => None,
            };
        }
        // EU, and EU a tick.
        let (tier, capacity, output) = match block {
            "batbox" => (1, 40_000, 32),
            "mfe" => (2, 600_000, 128),
            "mfsu" => (3, 10_000_000, 512),
            _ => return None,
        };
        Some(match key {
            "tier" => tier.into(),
            "maxStorage" => capacity.into(),
            "output" => output.into(),
            // Beside the state, whose copy is a tick old.
            "energy" => self.text("energy", 0.0)?.into(),
            "redstoneMode" => {
                let mode = self.name("mode").unwrap_or(REDSTONE_MODES[0]);
                (REDSTONE_MODES.iter().position(|name| *name == mode)? as i32).into()
            }
            _ => return None,
        })
    }

    fn redpower(&self, game: &Game<'_>, block: &str, key: &str) -> Option<Value> {
        let whole = |entry, missing| Some(Value::from(self.text(entry, missing)?.trunc()));
        match (block, key) {
            ("battery_box", "Charge") => {
                let volts = self.text("charge", 0.0)?.max(0.0) / CHARGE_PER_VOLT;
                Some((volts * TENTHS).trunc().into())
            }
            ("battery_box", "Storage") => whole("stored", 0.0),
            ("alloy_furnace" | "blulectric_furnace" | "blulectric_alloy_furnace", "Active") => {
                Some((game.native_block_property(self.place, "lit")? == "true").into())
            }
            ("alloy_furnace", "cooktime") => self.menu(game, 0),
            ("alloy_furnace", "burntime") => self.menu(game, 1),
            ("alloy_furnace", "totalburn") => self.menu(game, 2),
            ("blulectric_furnace" | "blulectric_alloy_furnace", "cooktime") => whole("cook", 0.0),
            ("disk_drive", "hasDisk") => Some(game.item_slot(self.place, 0).is_some().into()),
            ("disk_drive", "Active") => Some((self.text("act", 0.0)? != 0.0).into()),
            ("disk_drive", "accessTime") => whole("actime", 0.0),
            ("disk_drive", "sector") => whole("sect", 0.0),
            ("display", "cursX") => whole("cx", 0.0),
            ("display", "cursY") => whole("cy", 0.0),
            ("display", "cursMode") => whole("cm", 2.0),
            ("display", "kbpos") => whole("kbp", 0.0),
            ("cpu", "isRunning") => Some(self.running()?.into()),
            ("cpu", "sliceCycles") => whole("cyc", -1.0),
            ("cpu", "totalMemory") => Some(self.memory(game)?.into()),
            ("io_expander", "WBuf") => whole("wb", 0.0),
            ("io_expander", "RBuf") => whole("rb", 0.0),
            ("frame_motor", "Powered") => Some((self.text("was_powered", 0.0)? != 0.0).into()),
            _ => None,
        }
    }

    fn equivalent_exchange(&self, block: &str, key: &str) -> Option<Value> {
        match (block, key) {
            ("energy_condenser", "scaledEnergy") => self.number("scaled_energy"),
            ("dark_matter_furnace" | "red_matter_furnace", _) => match key {
                "furnaceBurnTime" => self.number("burn_time"),
                "currentItemBurnTime" => self.number("current_burn"),
                "furnaceCookTime" => self.number("cook_time"),
                _ => None,
            },
            _ if block.starts_with("energy_collector_mk") => match key {
                "woftFactor" => self.factor(),
                "accumulate" => self.number("accumulate"),
                "currentSunStatus" => self.number("sun_status"),
                "collectorSunTime" => self.number("sun_time"),
                "isUsingPower" => self.flag("using_power"),
                _ => None,
            },
            _ if block.starts_with("antimatter_relay_mk") => match key {
                "woftFactor" => self.factor(),
                "relayEnergyScaled" => self.number("scaled_energy"),
                _ => None,
            },
            _ => None,
        }
    }

    /// A number of the state: 0 in a machine that has not saved yet.
    fn number(&self, field: &str) -> Option<Value> {
        let Some(state) = &self.state else {
            return Some(0.into());
        };
        Some(state.get(field)?.as_f64()?.into())
    }

    /// A flag of the state; a machine that has not saved yet is not asked.
    fn flag(&self, field: &str) -> Option<Value> {
        Some(self.state.as_ref()?.get(field)?.as_bool()?.into())
    }

    /// A text of the state.
    fn name(&self, field: &str) -> Option<&str> {
        self.state.as_ref()?.get(field)?.as_str()
    }

    /// The time factor, which has no meaning before the first save.
    fn factor(&self) -> Option<Value> {
        Some(self.state.as_ref()?.get("time_factor")?.as_f64()?.into())
    }

    /// Where the quarry's head is, along one axis.
    fn head(&self, axis: usize) -> Option<Value> {
        let head = self.state.as_ref()?.get("head")?;
        Some(head.get(axis)?.as_f64()?.into())
    }

    /// An entry of the data itself as a number, `missing` when it is not there.
    fn text(&self, entry: &str, missing: f64) -> Option<f64> {
        self.texts
            .get(entry)
            .map_or(Some(missing), |text| text.parse().ok())
    }

    /// A number the machine keeps for its screen.
    fn menu(&self, game: &Game<'_>, slot: usize) -> Option<Value> {
        let host = &*game.host;
        let slots = host
            .block_entity(game.level, self.place)?
            .data_slots(host)?;
        Some(slots.get(slot).copied().unwrap_or(0).into())
    }

    fn tank(&self, index: usize) -> rekkit_core::fluid::FluidTank {
        // Only what is in it is asked, never how much fits.
        machine::tank(&self.nbt, index, 0)
    }

    fn amount(&self, index: usize) -> Value {
        f64::from(self.tank(index).amount_mb()).into()
    }

    fn liquid(&self, index: usize) -> Option<Value> {
        Some(self.tank(index).fluid_id()?.into())
    }

    /// Whether the processor runs; one without memory of its own was never started.
    fn running(&self) -> Option<bool> {
        Some(self.texts.contains_key("ram") && self.text("cyc", -1.0)? >= 0.0)
    }

    /// The processor's own memory and that of the modules in a line behind it.
    fn memory(&self, game: &Game<'_>) -> Option<i32> {
        let running = self.running()?;
        let back = match game.native_block_property(self.place, "facing").as_deref() {
            Some("down") => [0, 1, 0],
            Some("up") => [0, -1, 0],
            Some("south") => [0, 0, -1],
            Some("west") => [1, 0, 0],
            Some("east") => [-1, 0, 0],
            _ => [0, 0, 1],
        };
        let mut memory = MEMORY;
        for step in 1..=MODULES {
            let at = [0, 1, 2].map(|axis| self.place[axis] + back[axis] * step);
            if !game.is_loaded(at) {
                break;
            }
            match &*game.native_block(at) {
                "rustpower_2:ram_module" => memory += MEMORY,
                // The processor looks for bare backplanes only while it runs.
                "rustpower_2:backplane" => memory += if running { MEMORY } else { 0 },
                _ => break,
            }
        }
        Some(memory)
    }
}

/// The chambers in the 26 blocks around a reactor, which counts six at most.
fn chambers(game: &Game<'_>, [x, y, z]: [i32; 3]) -> i32 {
    let mut count = 0;
    for dx in -1..=1 {
        for dy in -1..=1 {
            for dz in -1..=1 {
                let at = [x + dx, y + dy, z + dz];
                if game.is_loaded(at)
                    && game.native_block(at) == "inrustrialcraft_2:reactor_chamber"
                {
                    count += 1;
                }
            }
        }
    }
    count.min(6)
}
