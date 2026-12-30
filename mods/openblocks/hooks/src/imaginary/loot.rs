//! The technicolor glasses in dungeon and mineshaft chests.

use mod_api::serde_json::json;
use mod_api::*;
use ox::base::config::settings;
use ox::imaginary::glasses::{WEIGHT, is_loot};

const GLASSES: &str = "openblocks:technicolor_glasses";

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// Asked when the tables load: a change of the setting counts from the next `/reload` on.
pub fn loot_table_load(event: &mut LootTableLoadEvent<'_>) {
    if !is_loot(event.id, settings().loot.technicolor_glasses) {
        return;
    }
    let entry = json!({ "type": "minecraft:item", "name": GLASSES, "weight": WEIGHT });
    let pool = event
        .table
        .get_mut("pools")
        .and_then(|pools| pools.get_mut(0));
    let entries = pool.and_then(|pool| pool.get_mut("entries"));
    match entries.and_then(|entries| entries.as_array_mut()) {
        Some(entries) => entries.push(entry),
        None => log::warn!("{} has no pool for {GLASSES}", event.id),
    }
}
