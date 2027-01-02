use mod_api::*;

const TABLES: [&str; 4] = [
    "minecraft:chests/simple_dungeon",
    "minecraft:chests/desert_pyramid",
    "minecraft:chests/jungle_temple",
    "minecraft:chests/stronghold_library",
];

pub const TREASURE: &str = "mystcraft:chests/treasure";

pub fn loot_table_load(event: &mut LootTableLoadEvent<'_>) {
    if !TABLES.contains(&event.id) {
        return;
    }
    let Some(pool) = event
        .table
        .get_mut("pools")
        .and_then(|pools| pools.as_array_mut())
        .and_then(|pools| pools.first_mut())
    else {
        return;
    };
    let Some(entries) = pool
        .get_mut("entries")
        .and_then(|entries| entries.as_array_mut())
    else {
        return;
    };
    entries.push(mod_api::serde_json::json!({
        "type": "minecraft:loot_table",
        "value": TREASURE,
        "weight": 10,
    }));
}
