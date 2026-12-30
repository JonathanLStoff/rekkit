//! Upgrades keep what the lesser item holds (`RecipeUpgrade`, `RecipeUpgradeOverride`): a tank, cell, capacitor or
//! satchel made with one lesser item of its own family takes over that item's stored data, capped at its own
//! capacity. A recipe with no lesser item in the grid (a frame, say) keeps nothing.

use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;
use thermal::carried::{self, Tier};
use thermal::cell::{CellItem, CellTier};
use thermal::machine::Tier as MachineTier;
use thermal::tool;

const NS: &str = "thermal_rustpansion:";
/// The custom data entries each family keeps. A tank's fluid, a capacitor's RF, a cell's `CellItem`, and a satchel's
/// slot list (the key `carried.rs` writes).
const FLUID: &str = "fluid";
const AMOUNT: &str = "amount";
const ENERGY: &str = "energy";
const CELL: &str = "cell";
const SATCHEL: &str = "thermal_rustpansion:satchel";
/// A machine's tier: "1" to "3" (`tier_of`, `with_tier`); no entry is basic.
const TIER: &str = "tier";

/// The family and rank of an item: rank is its capacity (a satchel's rank is its slot count). None for creative
/// items and everything else. Tank capacities are `TANKS` in tanks.rs; that table is private to its file.
fn kind(id: &str) -> Option<(&'static str, u64)> {
    let name = id.strip_prefix(NS)?;
    Some(match name {
        "tank_basic" => ("tank", 8_000),
        "tank_hardened" => ("tank", 32_000),
        "tank_reinforced" => ("tank", 128_000),
        "tank_resonant" => ("tank", 512_000),
        "cell_basic" => ("cell", CellTier::Basic.capacity()),
        "cell_hardened" => ("cell", CellTier::Hardened.capacity()),
        "cell_reinforced" => ("cell", CellTier::Reinforced.capacity()),
        "cell_resonant" => ("cell", CellTier::Resonant.capacity()),
        "capacitor_creative" => return None,
        _ if name.starts_with("capacitor_") => ("capacitor", tool::capacitor(id)?.capacity),
        "satchel_creative" => return None,
        _ if name.starts_with("satchel_") => {
            let tier = carried::tier_of(id)?;
            if matches!(tier, Tier::Creative) {
                return None;
            }
            ("satchel", tier.slots(0) as u64)
        }
        _ => return None,
    })
}

/// `prepare_item_craft_result`: a family result with exactly one lesser item of its family in the grid takes that
/// item's stored data.
pub fn result(host: &mut dyn ServerHost, event: &mut PrepareItemCraftResultEvent<'_>) {
    let Some(game) = Game::new(host) else {
        return;
    };
    let Some(id) = event
        .result
        .as_ref()
        .map(|result| game.item_id(result.item()))
    else {
        return;
    };
    if machine_name(&id).is_some() {
        machine(&game, &id, event);
        return;
    }
    let Some(result) = event.result.as_mut() else {
        return;
    };
    let Some((family, rank)) = kind(&id) else {
        return;
    };
    let lesser: Vec<&ItemStack> = event
        .inputs
        .iter()
        .flatten()
        .filter(|input| {
            kind(&game.item_id(input.item()))
                .is_some_and(|(other, other_rank)| other == family && other_rank < rank)
        })
        .collect();
    let [old] = lesser.as_slice() else {
        return;
    };
    let entries = carried(family, rank, &bridge::custom_data(old));
    if !entries.is_empty() {
        bridge::set_custom_data(result, &entries, None);
    }
}

/// The English names of the tiered machines, as their items are named.
const MACHINES: [(&str, &str); 12] = [
    ("furnace", "Furnace"),
    ("pulverizer", "Pulverizer"),
    ("sawmill", "Sawmill"),
    ("smelter", "Smelter"),
    ("crucible", "Magma Crucible"),
    ("transposer", "Fluid Transposer"),
    ("precipitator", "Glacial Precipitator"),
    ("extruder", "Igneous Extruder"),
    ("accumulator", "Atmospheric Accumulator"),
    ("assembler", "Cyclic Assembler"),
    ("charger", "Energetic Infuser"),
    ("insolator", "Phytogenic Insolator"),
];

/// The ingot and gear tags of each machine upgrade, and the tier each makes.
const UPGRADES: [(MachineTier, &str, &str); 3] = [
    (MachineTier::Hardened, "c:ingots/invar", "c:gears/electrum"),
    (
        MachineTier::Reinforced,
        "c:glass_blocks/hardened",
        "c:gears/signalum",
    ),
    (MachineTier::Resonant, "c:ingots/silver", "c:gears/enderium"),
];

fn machine_name(id: &str) -> Option<&'static str> {
    let name = id.strip_prefix(NS)?;
    MACHINES
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, english)| *english)
}

/// The tier the grid's ingredients name: the upgrade whose ingot and gear are both among the inputs.
fn upgrade_target(game: &Game, ids: &[String]) -> Option<MachineTier> {
    let has = |tag: &str| ids.iter().any(|id| super::sides::tagged(game, id, tag));
    UPGRADES
        .iter()
        .find(|(_, ingot, gear)| has(ingot) && has(gear))
        .map(|(tier, _, _)| *tier)
}

/// A machine upgrade (`tier.rs`): the same machine must be in the grid exactly once and be one tier lower than the
/// tier the ingredients name, else the result is cleared. The upgraded machine keeps every entry of that machine's
/// data, with its new tier. A grid with no same machine is a base recipe and is left alone.
fn machine(game: &Game, id: &str, event: &mut PrepareItemCraftResultEvent<'_>) {
    let ids: Vec<String> = event
        .inputs
        .iter()
        .flatten()
        .map(|input| game.item_id(input.item()))
        .collect();
    let Some(target) = upgrade_target(game, &ids) else {
        return;
    };
    let same: Vec<&ItemStack> = event
        .inputs
        .iter()
        .flatten()
        .filter(|input| game.item_id(input.item()) == id)
        .collect();
    if same.is_empty() {
        return;
    }
    let [old] = same.as_slice() else {
        *event.result = None;
        return;
    };
    let Some(tier) = thermal::tier::upgrade(tier_of(old), target) else {
        *event.result = None;
        return;
    };
    let Some(result) = event.result.as_mut() else {
        return;
    };
    let name = display_name(id, tier);
    bridge::set_custom_data(result, &bridge::custom_data(old), name.as_deref());
    with_tier(result, tier);
}

/// The display name of machine item `id` at `tier`: "Hardened Furnace" and so on. None for basic or an unknown machine.
pub fn display_name(id: &str, tier: MachineTier) -> Option<String> {
    let english = machine_name(id)?;
    let word = match tier {
        MachineTier::Basic => return None,
        MachineTier::Hardened => "Hardened",
        MachineTier::Reinforced => "Reinforced",
        MachineTier::Resonant => "Resonant",
    };
    Some(format!("{word} {english}"))
}

/// The machine tier a stack carries: "1" to "3" in its `tier` entry. No entry, or any other text, is basic.
pub fn tier_of(stack: &ItemStack) -> MachineTier {
    match bridge::custom_data(stack).get(TIER).map(String::as_str) {
        Some("1") => MachineTier::Hardened,
        Some("2") => MachineTier::Reinforced,
        Some("3") => MachineTier::Resonant,
        _ => MachineTier::Basic,
    }
}

/// Sets a machine stack's tier: basic removes the `tier` entry, the others write "1" to "3". The name is not changed.
pub fn with_tier(stack: &mut ItemStack, tier: MachineTier) {
    let text = match tier {
        MachineTier::Basic => None,
        MachineTier::Hardened => Some("1"),
        MachineTier::Reinforced => Some("2"),
        MachineTier::Resonant => Some("3"),
    };
    match text {
        Some(text) => bridge::set_custom_data(
            stack,
            &HashMap::from([(TIER.to_string(), text.to_string())]),
            None,
        ),
        None => bridge::remove_custom_data(stack, TIER),
    }
}

/// The entries the new item of `family` takes from the lesser item's `data`, capped at the new item's `rank`.
/// Nothing when the data does not read, or a satchel's slots would not fit: the upgrade then keeps nothing.
fn carried(family: &str, rank: u64, data: &HashMap<String, String>) -> HashMap<String, String> {
    let mut entries = HashMap::new();
    match family {
        "tank" => {
            let (Some(fluid), Some(mb)) = (data.get(FLUID), number(data.get(AMOUNT))) else {
                return entries;
            };
            entries.insert(FLUID.to_string(), fluid.clone());
            entries.insert(AMOUNT.to_string(), mb.min(rank).to_string());
        }
        "capacitor" => {
            if let Some(rf) = number(data.get(ENERGY)) {
                entries.insert(ENERGY.to_string(), rf.min(rank).to_string());
            }
        }
        "cell" => {
            let Some(mut cell) = data
                .get(CELL)
                .and_then(|text| ::serde_json::from_str::<CellItem>(text).ok())
            else {
                return entries;
            };
            // RecipeUpgradeOverride: the rates become the new tier's maximum; the energy is capped at its capacity.
            let Some(tier) = [
                CellTier::Basic,
                CellTier::Hardened,
                CellTier::Reinforced,
                CellTier::Resonant,
            ]
            .into_iter()
            .find(|tier| tier.capacity() == rank) else {
                return entries;
            };
            cell.energy = cell.energy.min(rank);
            cell.send = tier.max_transfer();
            cell.receive = tier.max_transfer();
            if let Ok(text) = ::serde_json::to_string(&cell) {
                entries.insert(CELL.to_string(), text);
            }
        }
        _ => {
            // The new satchel's slot list must have its own length: `load` refuses a longer one.
            let Some(mut slots) = data.get(SATCHEL).and_then(|text| {
                ::serde_json::from_str::<Vec<Option<::serde_json::Value>>>(text).ok()
            }) else {
                return entries;
            };
            if slots.len() as u64 > rank {
                return entries;
            }
            slots.resize(rank as usize, None);
            if let Ok(text) = ::serde_json::to_string(&slots) {
                entries.insert(SATCHEL.to_string(), text);
            }
        }
    }
    entries
}

fn number(text: Option<&String>) -> Option<u64> {
    text?.parse().ok()
}
