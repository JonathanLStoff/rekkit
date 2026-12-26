//! One file for each kind of block. Every part is registered for this mod's own blocks and items,
//! so no hook ever sees another mod's.

pub mod armour;
pub mod barrel;
pub mod blast;
pub mod cables;
mod canner;
pub mod consumables;
mod cropmatron;
mod cropnalyzer;
pub mod crops;
pub mod eu;
pub mod explosives;
pub mod fence;
mod fields;
pub mod foam;
mod furnaces;
pub mod gear;
pub mod generators;
pub mod items;
pub mod keeps;
pub mod kit;
mod luminator;
mod machines;
mod matter;
mod miner;
pub mod motion;
pub mod net;
pub mod personal;
mod reactor;
mod reader;
pub mod scaffold;
pub mod sheets;
pub mod shield;
mod storage;
mod teleporter;
pub mod toolbox;
pub mod tools;
pub mod tree;
mod utility_armour;
mod wrench;

use ic2::Direction;
use mod_api::Registrar;
use rekkit_hooks::Game;

pub fn register(r: &mut dyn Registrar) {
    for menu in [
        "inrustrialcraft_2:generic_9x1",
        "inrustrialcraft_2:generic_9x6",
    ] {
        r.menu_part(menu, kit::SlotRules);
    }
    blast::register(r);
    cables::register(r);
    explosives::register(r);
    fence::register(r);
    generators::register(r);
    machines::register(r);
    furnaces::register(r);
    canner::register(r);
    matter::register(r);
    scaffold::register(r);
    sheets::register(r);
    storage::register(r);
    items::register(r);
    reactor::register(r);
    tools::register(r);
    tree::register(r);
    gear::register(r);
    wrench::register(r);
    personal::register(r);
    luminator::register(r);
    miner::register(r);
    fields::register(r);
    teleporter::register(r);
    crops::register(r);
    foam::register(r);
    consumables::register(r);
    reader::register(r);
    cropmatron::register(r);
    cropnalyzer::register(r);
    barrel::register(r);
    toolbox::register(r);
}

/// Whether slot `slot` of the block `name` takes the item from a player.
fn slot_takes(name: &str, slot: usize, id: &str) -> bool {
    use ic2::machine::{canner, furnaces, matter};
    const SCRAP: &str = "inrustrialcraft_2:scrap";
    const SCRAP_BOX: &str = "inrustrialcraft_2:scrap_box";
    match name {
        "electric_furnace" | "macerator" | "extractor" | "compressor" | "recycler" => {
            machines::takes(slot, id)
        }
        "batbox" | "mfe" | "mfsu" => storage::takes(slot, id),
        "crop_matron" => cropmatron::takes(slot, id),
        "generator" | "geothermal_generator" | "water_mill" | "solar_panel" | "wind_mill" => {
            slot != 0 || kit::is_electric(id)
        }
        "miner" | "pump" => miner::takes(name, slot, id),
        "terraformer" => fields::takes(id),
        "trade_o_mat" => slot != 3,
        "energy_o_mat" => {
            slot != 2 || id.starts_with("inrustrialcraft_2:") && id.ends_with("_upgrade")
        }
        "nuclear_reactor" => reactor::takes(id),
        "iron_furnace" => slot != furnaces::IRON_OUTPUT,
        "induction_furnace" => match slot {
            furnaces::INDUCTION_FUEL => kit::is_battery(id),
            slot => slot < furnaces::INDUCTION_FUEL,
        },
        "canning_machine" => match slot {
            canner::CHARGE_SLOT => kit::is_battery(id),
            slot => slot != canner::OUTPUT_SLOT,
        },
        "mass_fabricator" => slot == matter::AMPLIFIER_SLOT && matches!(id, SCRAP | SCRAP_BOX),
        "electrolyzer" => match slot {
            matter::WATER_SLOT => id == "inrustrialcraft_2:water_cell",
            _ => id == "inrustrialcraft_2:electrolyzed_water_cell",
        },
        _ => true,
    }
}

/// The value of a `facing` property, and the name of a side's own property.
pub const fn label(d: Direction) -> &'static str {
    match d {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

/// `IC2.explodeMachineAt`: the machine is gone, and what stands by it suffers.
pub fn explode_machine(game: &mut Game, pos: [i32; 3]) {
    let (power, drops) = match game.native_block(pos).as_str() {
        "inrustrialcraft_2:luminator" => (0.5, 0.85),
        "inrustrialcraft_2:mass_fabricator" => (15.0, 0.01),
        _ => (blast::MACHINE.power, blast::MACHINE.drops),
    };
    game.set_block(pos, "minecraft:air");
    let center = pos.map(|c| f64::from(c) + 0.5);
    let charge = blast::Charge {
        power,
        drops,
        ..blast::MACHINE
    };
    blast::explode(game, center, &charge);
}
