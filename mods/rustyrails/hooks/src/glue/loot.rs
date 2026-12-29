//! RustyRails's chest loot: what `LootPlugin` adds to the vanilla chests, as pools on those tables when they load.
//! The list is `mods/rustyrails/chest_loot.json`; each function names the chests it reaches (`LootPlugin`).

use mod_api::*;
use std::sync::OnceLock;

/// The rows of `chest_loot.json`, read once.
static ROWS: OnceLock<Vec<Row>> = OnceLock::new();

#[derive(::serde::Deserialize)]
struct Row {
    item: String,
    function: String,
    count: Option<[u32; 2]>,
    weight: u32,
}

/// The vanilla chests each `LootPlugin` function adds to.
fn tables_of(function: &str) -> &'static [&'static str] {
    const WARRIOR: &[&str] = &[
        "minecraft:chests/village/village_blacksmith",
        "minecraft:chests/simple_dungeon",
        "minecraft:chests/desert_pyramid",
        "minecraft:chests/jungle_temple",
        "minecraft:chests/stronghold_corridor",
        "minecraft:chests/stronghold_crossing",
    ];
    const MINESHAFT: &[&str] = &["minecraft:chests/abandoned_mineshaft"];
    const TOOL: &[&str] = &[
        "minecraft:chests/abandoned_mineshaft",
        "minecraft:chests/village/village_blacksmith",
    ];
    match function {
        "warrior" => WARRIOR,
        "mineshaft" => MINESHAFT,
        "tool" => TOOL,
        // Its function is not read yet (`fuel.coke`): nothing is added.
        _ => &[],
    }
}

fn rows() -> &'static [Row] {
    ROWS.get_or_init(|| {
        let text = include_str!("../../../chest_loot.json");
        ::serde_json::from_str(text).unwrap_or_default()
    })
}

/// One entry of a pool: the item, its weight, and its count when the original gives one.
fn entry(row: &Row) -> mod_api::serde_json::Value {
    let mut entry = mod_api::serde_json::json!({
        "type": "minecraft:item",
        "name": row.item,
        "weight": row.weight,
    });
    if let Some([min, max]) = row.count {
        entry["functions"] = mod_api::serde_json::json!([{
            "function": "minecraft:set_count",
            "count": { "type": "minecraft:uniform", "min": min, "max": max },
            "add": false,
        }]);
    }
    entry
}

/// `loot_table_load`: the items join the chest's first pool with their original weights, so each roll draws
/// them beside the vanilla entries (`ChestGenHooks.addItem`). A table with no pool gets one, with one roll.
pub fn loot_table_load(_: &dyn DataLoadContext, event: &mut LootTableLoadEvent<'_>) {
    let entries: Vec<mod_api::serde_json::Value> = rows()
        .iter()
        .filter(|row| tables_of(&row.function).contains(&event.id))
        .map(entry)
        .collect();
    if entries.is_empty() {
        return;
    }
    let pools = event
        .table
        .get_mut("pools")
        .and_then(|pools| pools.as_array_mut());
    match pools.and_then(|pools| pools.first_mut()) {
        Some(pool) => match pool.get_mut("entries").and_then(|e| e.as_array_mut()) {
            Some(list) => list.extend(entries),
            None => pool["entries"] = mod_api::serde_json::json!(entries),
        },
        None => {
            event.table["pools"] = mod_api::serde_json::json!([{ "rolls": 1, "entries": entries }]);
        }
    }
}
