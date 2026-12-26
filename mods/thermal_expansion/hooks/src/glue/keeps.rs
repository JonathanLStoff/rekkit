//! Upgrades keep what the lesser item holds (`RecipeUpgrade`, `RecipeUpgradeOverride`): a tank, cell, capacitor or
//! satchel made with one lesser item of its own family takes over that item's stored data, capped at its own
//! capacity. A recipe with no lesser item in the grid (a frame, say) keeps nothing.

use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;
use thermal::carried::{self, Tier};
use thermal::cell::{CellItem, CellTier};
use thermal::tool;

const NS: &str = "thermal_expansion:";
/// The custom data entries each family keeps. A tank's fluid, a capacitor's RF, a cell's `CellItem`, and a satchel's
/// slot list (the key `carried.rs` writes).
const FLUID: &str = "fluid";
const AMOUNT: &str = "amount";
const ENERGY: &str = "energy";
const CELL: &str = "cell";
const SATCHEL: &str = "thermal_expansion:satchel";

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
            ("satchel", tier.slots() as u64)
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
    let Some(result) = event.result.as_mut() else {
        return;
    };
    let Some((family, rank)) = kind(&game.item_id(result.item())) else {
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
