//! The data of the thaumium gear and the robes that no scenario shows: rarity, enchantability, the worn layer,
//! the recipes, and what mends by vis.

use serde_json::Value;
use std::path::{Path, PathBuf};
use thaumrust_3::items::vis_repair::REPAIRABLE;

const DATA: &str = "content/data/thaumrust_3";
const ASSETS: &str = "content/assets/thaumrust_3";
const INGOT: &str = "thaumrust_3:thaumium_ingot";
const FABRIC: &str = "thaumrust_3:enchanted_fabric";

type Pattern = &'static [&'static str];
/// Id, enchantability, recipe.
type Tool = (&'static str, i64, Pattern);
/// Id, uses, layer, recipe.
type Armour = (&'static str, i64, &'static str, Pattern);

const TOOLS: [Tool; 5] = [
    ("thaumium_shovel", 22, &["I", "S", "S"]),
    ("thaumium_pickaxe", 22, &["III", " S ", " S "]),
    ("thaumium_axe", 22, &["II", "SI", "S "]),
    ("thaumium_sword", 22, &["I", "I", "S"]),
    ("thaumium_hoe", 5, &["II", "S ", "S "]),
];

const HELMET: Pattern = &["III", "I I"];
const CHESTPLATE: Pattern = &["I I", "III", "III"];
const LEGGINGS: Pattern = &["III", "I I", "I I"];
const BOOTS: Pattern = &["I I", "I I"];

const THAUMIUM: [Armour; 4] = [
    ("thaumium_helmet", 275, "humanoid", HELMET),
    ("thaumium_chestplate", 400, "humanoid", CHESTPLATE),
    ("thaumium_leggings", 375, "humanoid_leggings", LEGGINGS),
    ("thaumium_boots", 325, "humanoid", BOOTS),
];

const ROBES: [Armour; 3] = [
    ("thaumaturges_robe", 400, "humanoid", CHESTPLATE),
    ("thaumaturges_leggings", 375, "humanoid_leggings", LEGGINGS),
    ("thaumaturges_boots", 325, "humanoid", BOOTS),
];

fn path(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn json(file: &str) -> Value {
    let text = std::fs::read_to_string(path(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file}: {e}"))
}

fn components(id: &str) -> Value {
    json(&format!("{DATA}/horizon/item/{id}.json"))["components"].take()
}

fn check_item(id: &str, enchantability: i64, uses: i64) {
    let item = json(&format!("{DATA}/horizon/item/{id}.json"));
    let components = &item["components"];
    let enchantable = &components["minecraft:enchantable"]["value"];
    assert_eq!(item["rarity"], "uncommon", "{id}");
    assert_eq!(enchantable, enchantability, "{id}");
    assert_eq!(components["minecraft:max_damage"], uses, "{id}");
}

fn check_recipe(kind: &str, id: &str, pattern: Pattern, ingredient: &str) -> Value {
    let recipe = json(&format!("{DATA}/recipe/{kind}/{id}.json"));
    assert_eq!(recipe["pattern"], serde_json::json!(pattern), "{id}");
    assert_eq!(recipe["key"]["I"], ingredient, "{id}");
    assert_eq!(recipe["result"]["id"], format!("thaumrust_3:{id}"));
    assert_eq!(recipe["result"]["count"], 1, "{id}");
    recipe
}

fn check_worn(id: &str, uses: i64, asset: &str, layer: &str) {
    check_item(id, 25, uses);
    let name = format!("thaumrust_3:{asset}");
    let worn = &components(id)["minecraft:equippable"]["asset_id"];
    assert_eq!(worn, &name, "{id}");
    let equipment = json(&format!("{ASSETS}/equipment/{asset}.json"));
    assert_eq!(equipment["layers"][layer][0]["texture"], name, "{id}");
    let texture = format!("{ASSETS}/textures/entity/equipment/{layer}/{asset}.png");
    assert!(path(&texture).is_file(), "{texture}");
}

#[test]
fn thaumium_tools_have_their_values_and_recipes() {
    for (id, enchantability, pattern) in TOOLS {
        check_item(id, enchantability, 400);
        let recipe = check_recipe("crafting", id, pattern, INGOT);
        assert_eq!(recipe["key"]["S"], "minecraft:stick", "{id}");
    }
}

#[test]
fn thaumium_armour_has_its_values_layers_and_recipes() {
    for (id, uses, layer, pattern) in THAUMIUM {
        check_worn(id, uses, "thaumium", layer);
        check_recipe("crafting", id, pattern, INGOT);
    }
}

#[test]
fn robes_have_their_values_layers_and_recipes() {
    for ((id, uses, layer, pattern), vis) in ROBES.into_iter().zip([50, 50, 40]) {
        check_worn(id, uses, "robes", layer);
        let recipe = check_recipe("arcane", id, pattern, FABRIC);
        assert_eq!(recipe["vis"], vis, "{id}");
        assert_eq!(recipe["research"], "ROBES", "{id}");
    }
}

/// A sword held up in the original's game: `(damage + 1) / 2` gets through from every side, but for what armour does
/// not stop either, and it costs the sword nothing.
#[test]
fn the_sword_of_the_zephyr_guards_as_a_sword_of_its_time() {
    let guard = &components("sword_of_the_zephyr")["minecraft:blocks_attacks"];
    let reductions = guard["damage_reductions"].as_array().unwrap();
    assert_eq!(reductions.len(), 1);
    assert_eq!(reductions[0]["horizontal_blocking_angle"], 180.0);
    let (base, factor) = (&reductions[0]["base"], &reductions[0]["factor"]);
    for (damage, through) in [(1.0, 1.0), (4.0, 2.5), (7.0, 4.0)] {
        let blocked = base.as_f64().unwrap() + factor.as_f64().unwrap() * damage;
        assert_eq!(damage - blocked, through);
    }
    assert_eq!(guard["bypassed_by"], "#minecraft:bypasses_armor");
    assert_eq!(guard["item_damage"]["base"], 0.0);
    assert_eq!(guard["item_damage"]["factor"], 0.0);
    assert_eq!(guard["disable_cooldown_scale"], 0.0);
}

#[test]
fn all_19_kinds_of_gear_mend_by_vis() {
    let tag = REPAIRABLE.replace("thaumrust_3:", "");
    let tag = json(&format!("{DATA}/tags/item/{tag}.json"));
    let ids = tag["values"].as_array().unwrap().iter();
    let mut found: Vec<String> = ids
        .map(|id| id.as_str().unwrap().replace("thaumrust_3:", ""))
        .collect();
    let mut expected = vec![
        "sword_of_the_zephyr",
        "shovel_of_the_earthmover",
        "pickaxe_of_the_core",
        "axe_of_the_stream",
        "hoe_of_growth",
        "goggles_of_revealing",
        "boots_of_the_traveller",
    ];
    expected.extend(TOOLS.map(|tool| tool.0));
    expected.extend(THAUMIUM.map(|armour| armour.0));
    expected.extend(ROBES.map(|armour| armour.0));
    found.sort_unstable();
    expected.sort_unstable();
    assert_eq!(found, expected);
    for id in &found {
        assert!(components(id)["minecraft:max_damage"].is_u64(), "{id}");
    }
}
