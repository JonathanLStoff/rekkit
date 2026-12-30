use mod_api::*;

const CHESTS: [&str; 2] = [
    "minecraft:chests/simple_dungeon",
    "blood_rust:chests/demon_village",
];

const CHANCE_PER_WEIGHT: i32 = 5;

const ROWS: [(&str, u32); 7] = [
    ("blood_rust:standard_binding_agent", 3),
    ("blood_rust:mundane_power_catalyst", 1),
    ("blood_rust:average_power_catalyst", 1),
    ("blood_rust:greater_power_catalyst", 1),
    ("blood_rust:mundane_lengthening_catalyst", 1),
    ("blood_rust:average_lengthening_catalyst", 1),
    ("blood_rust:greater_lengthening_catalyst", 1),
];

pub fn loot_table_load(event: &mut LootTableLoadEvent<'_>) {
    if !CHESTS.contains(&event.id) {
        return;
    }
    let Some(entries) = event
        .table
        .pointer_mut("/pools/0/entries")
        .and_then(|entries| entries.as_array_mut())
    else {
        return;
    };
    let config = super::config::get();
    let chances = [
        config.standard_binding_agent_chance,
        config.mundane_power_catalyst_chance,
        config.average_power_catalyst_chance,
        config.greater_power_catalyst_chance,
        config.mundane_lengthening_catalyst_chance,
        config.average_lengthening_catalyst_chance,
        config.greater_lengthening_catalyst_chance,
    ];
    entries.extend(
        ROWS.into_iter()
            .zip(chances)
            .filter_map(|((name, max), chance)| {
                let weight = chance / CHANCE_PER_WEIGHT;
                (weight > 0).then(|| {
                    mod_api::serde_json::json!({
                        "type": "minecraft:item",
                        "name": name,
                        "weight": weight,
                        "modifier": [{
                            "type": "minecraft:set_count",
                            "count": { "type": "minecraft:uniform", "min": 1, "max": max },
                        }],
                    })
                })
            }),
    );
}
