//! What the mod's data files must have of the original and no scenario shows: sounds, chances, weights and values,
//! each held against the contract's facts, and that every id the code and the creative tab name exists.

use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use thaumrust_3::aspects::aspect::Aspect;
use thaumrust_3::golems::state::{Core, GolemKind};
use thaumrust_3::items::charged_wand::ChargedWand;
use thaumrust_3::items::golem_items::core_item_name;
use thaumrust_3::items::wand_vis::CastingWand;
use thaumrust_3::magic_mirror::transport::EXIT_DELAY;
use thaumrust_3::magical_flowers::Flower;
use thaumrust_3::magical_saplings::Sapling;
use thaumrust_3::{infused_stone, marker, tallow_candle, warded_stone, warding};

const DATA: &str = "content/data/thaumrust_3";
const ASSETS: &str = "content/assets/thaumrust_3";
const MOD: &str = "thaumrust_3:";

fn path(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn json(file: &str) -> Value {
    let text = std::fs::read_to_string(path(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file}: {e}"))
}

fn contract(name: &str) -> Value {
    json(&format!(
        "../../planning/mods/thaumrust_3.contract/{name}.json"
    ))
}

fn list(value: &Value) -> &Vec<Value> {
    value.as_array().unwrap_or_else(|| panic!("{value}"))
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_else(|| panic!("{value}"))
}

/// The files with this ending under a folder, at any depth.
fn files(folder: &Path, ending: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path, ending));
        } else if path.extension().is_some_and(|e| e == ending) {
            found.push(path);
        }
    }
    found
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap().to_str().unwrap().to_owned()
}

/// The mod's own blocks and items, without the namespace.
struct Registered {
    blocks: BTreeSet<String>,
    items: BTreeSet<String>,
}

impl Registered {
    fn read() -> Self {
        let mut blocks = BTreeSet::new();
        let mut items: BTreeSet<_> = files(&path(&format!("{DATA}/horizon/item")), "json")
            .iter()
            .map(|file| stem(file))
            .collect();
        for file in files(&path(&format!("{DATA}/horizon/block")), "json") {
            let block: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
            if block["item"] != false {
                items.insert(stem(&file));
            }
            blocks.insert(stem(&file));
        }
        Self { blocks, items }
    }

    fn check(&self, item: bool, id: &str, from: &str) {
        let known = if item { &self.items } else { &self.blocks };
        let kind = if item { "item" } else { "block" };
        let name = id.strip_prefix(MOD).unwrap_or(id);
        assert!(known.contains(name), "{from}: no {kind} {id}");
    }
}

/// The code of every file of both crates, without its tests.
fn sources() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for folder in ["src", "hooks/src"] {
        for file in files(&path(folder), "rs") {
            let code = std::fs::read_to_string(&file).unwrap();
            let code = code.split("#[cfg(test)]").next().unwrap().to_owned();
            found.push((file.display().to_string(), code));
        }
    }
    found
}

/// The name of a file's module.
fn module(file: &str) -> String {
    let file = Path::new(file);
    match stem(file).as_str() {
        "mod" => stem(file.parent().unwrap()),
        name => name.to_owned(),
    }
}

/// `const NAME: &str = "thaumrust_3:..."` of every file, as name, module and id. Many files have a `BLOCK`.
fn id_constants(sources: &[(String, String)]) -> Vec<(&str, String, &str)> {
    let mut found = Vec::new();
    for (file, code) in sources {
        for rest in code.split("const ").skip(1) {
            let Some((name, rest)) = rest.split_once(": &str =") else {
                continue;
            };
            let value = rest.trim_start().strip_prefix('"');
            let value = value.and_then(|value| value.split('"').next());
            if let Some(id) = value.filter(|id| id.starts_with(MOD)) {
                found.push((name, module(file), id));
            }
        }
    }
    found
}

/// The engine refuses an unknown key only when a world starts. A constant is looked up in the module before its
/// name, else in the file itself and every module the file uses.
#[test]
fn every_key_the_code_asks_for_exists() {
    let registered = Registered::read();
    let sources = sources();
    let constants = id_constants(&sources);
    let mut checked = 0;
    for (file, code) in &sources {
        for (call, item) in [("block_key(", false), ("item_key(", true)] {
            for rest in code.split(call).skip(1) {
                let argument = rest.split(')').next().unwrap().trim();
                if let Some(literal) = argument.strip_prefix('"') {
                    let id = literal.trim_end_matches('"');
                    if id.starts_with(MOD) {
                        registered.check(item, id, file);
                        checked += 1;
                    }
                    continue;
                }
                let mut parts = argument.rsplit("::");
                let name = parts.next().unwrap();
                let before = parts.next();
                let named: Vec<_> = constants.iter().filter(|c| c.0 == name).collect();
                let exact = named.iter().any(|c| Some(c.1.as_str()) == before);
                for (_, of, id) in named {
                    let used = if exact {
                        Some(of.as_str()) == before
                    } else {
                        *of == module(file) || code.contains(&format!("{of}::"))
                    };
                    if used {
                        registered.check(item, id, &format!("{file} {name}"));
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 50, "{checked}");
}

#[test]
fn every_kind_the_code_goes_over_exists() {
    let registered = Registered::read();
    let mut blocks: Vec<&str> = Vec::new();
    blocks.extend(Flower::ALL.map(Flower::id));
    blocks.extend(Sapling::ALL.map(Sapling::id));
    blocks.extend(infused_stone::Kind::ALL.map(infused_stone::Kind::block));
    blocks.extend(marker::NAMES);
    blocks.extend(tallow_candle::BLOCKS);
    blocks.extend(warded_stone::STONES.map(|stone| stone.0));
    blocks.extend(warding::BLOCKS);
    for block in blocks {
        registered.check(false, block, "blocks");
    }
    let mut items: Vec<&str> = Vec::new();
    items.extend(CastingWand::ALL.map(CastingWand::id));
    items.extend(ChargedWand::ALL.map(ChargedWand::id));
    items.extend(GolemKind::ALL.map(GolemKind::placer_name));
    items.extend(Core::ALL.map(core_item_name));
    items.extend(warded_stone::STONES.map(|stone| stone.0));
    for item in items {
        registered.check(true, item, "items");
    }
}

#[test]
fn the_creative_tab_and_its_icon_name_registered_items() {
    let registered = Registered::read();
    let tab = json(&format!("{DATA}/horizon/creative_tab/thaumrust_3.json"));
    assert_eq!(tab["icon"], "thaumrust_3:alumentum");
    let mut ids = vec![text(&tab["icon"])];
    for entry in list(&tab["items"]) {
        ids.push(entry.as_str().unwrap_or_else(|| text(&entry["id"])));
    }
    assert!(ids.len() > 100);
    for id in ids {
        registered.check(true, id, "the tab");
    }
}

#[test]
fn all_26_sounds_have_their_53_files() {
    let ours = json(&format!("{ASSETS}/sounds.json"));
    let ours = ours.as_object().unwrap();
    let facts = contract("sounds")["facts"]["b"]["sounds"].take();
    let facts = facts.as_object().unwrap();
    assert_eq!(facts.len(), 26);
    assert!(ours.keys().eq(facts.keys()), "{:?}", ours.keys());
    let mut count = 0;
    for (sound, expected) in facts {
        let mut found = BTreeSet::new();
        for entry in list(&ours[sound]["sounds"]) {
            let name = entry.as_str().unwrap_or_else(|| text(&entry["name"]));
            let name = name.strip_prefix(MOD).expect(name);
            let file = path(&format!("{ASSETS}/sounds/{name}.ogg"));
            let start = std::fs::read(&file).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(start.starts_with(b"OggS"), "{name}");
            found.insert(format!("{}.ogg", stem(&file)));
            count += 1;
        }
        let expected: BTreeSet<_> = list(expected).iter().map(|f| text(f).to_owned()).collect();
        assert_eq!(found, expected, "{sound}");
    }
    assert_eq!(count, 53);
}

/// `1 + nextInt(fortune + 1)` amber (`BlockCustomOre`:85).
#[test]
fn amber_bearing_stone_drops_1_to_1_more_a_level_evenly() {
    let table = json(&format!(
        "{DATA}/loot_table/blocks/amber_bearing_stone.json"
    ));
    assert_eq!(list(&table["pools"]).len(), 1);
    let children = list(&table["pools"][0]["entries"][0]["children"]);
    let amber = children.last().unwrap();
    assert_eq!(amber["name"], "thaumrust_3:amber");
    let bonus = &amber["modifier"][0];
    assert_eq!(bonus["type"], "minecraft:apply_bonus");
    assert_eq!(bonus["enchantment"], "minecraft:fortune");
    assert_eq!(bonus["formula"], "minecraft:uniform_bonus_count");
    assert_eq!(bonus["parameters"], json!({ "bonusMultiplier": 1 }));
}

#[test]
fn the_thaumometer_is_uncommon_and_cannot_be_repaired() {
    let item = json(&format!("{DATA}/horizon/item/thaumometer.json"));
    assert_eq!(item["rarity"], "uncommon");
    // Without uses there is nothing to repair; its template has none either.
    assert_eq!(item["template"], "minecraft:iron_nugget");
    assert!(item["components"]["minecraft:max_damage"].is_null());
    assert!(item["components"]["minecraft:repairable"].is_null());
}

#[test]
fn aspects_have_the_originals_names_colours_and_flags() {
    let table = contract("aspects")["aspect_table"].take();
    let expected: BTreeMap<_, _> = list(&table)
        .iter()
        .map(|aspect| (text(&aspect["key"]), aspect.clone()))
        .collect();
    let ours: BTreeMap<_, _> = Aspect::ALL
        .iter()
        .map(|aspect| {
            let value = json!({
                "key": aspect.key(), "id": aspect.id(), "name": aspect.name(),
                "meaning": aspect.meaning(), "element": aspect.element(),
                "aggressive": aspect.is_aggressive(), "color": aspect.color(),
            });
            (aspect.key(), value)
        })
        .collect();
    assert_eq!(expected.len(), 49);
    assert_eq!(ours, expected);
}

#[test]
fn enchantments_have_the_originals_weights_levels_and_costs() {
    let lang = json(&format!("{ASSETS}/lang/en_us.json"));
    let table = contract("enchantments")["definitions"].take();
    assert_eq!(list(&table).len(), 6);
    for fact in list(&table) {
        let name = text(&fact["id"]).strip_prefix(MOD).unwrap();
        let ours = json(&format!("{DATA}/enchantment/{name}.json"));
        let cost = |of: &str| {
            json!({
                "base": fact[format!("{of}_base")],
                "per_level_above_first": fact[format!("{of}_per_level")],
            })
        };
        assert_eq!(ours["weight"], fact["weight"], "{name}");
        assert_eq!(ours["max_level"], fact["max_level"], "{name}");
        assert_eq!(ours["min_cost"], cost("min_cost"), "{name}");
        assert_eq!(ours["max_cost"], cost("max_cost"), "{name}");
        let key = text(&ours["description"]["translate"]);
        assert_eq!(lang[key], fact["name"], "{name}");
    }
}

/// The items of a pool as `(item, min, max, weight)`.
fn drops(pool: &Value) -> Vec<(String, u64, u64, u64)> {
    let entries = list(&pool["entries"]).iter();
    let mut found: Vec<_> = entries
        .filter(|entry| entry["type"] == "minecraft:item")
        .map(|entry| {
            let modifier = &entry["modifier"];
            let modifier = modifier.get(0).unwrap_or(modifier);
            let count = &modifier["count"];
            let bound = |which: &str| match count {
                Value::Null => 1,
                count => count[which].as_f64().unwrap() as u64,
            };
            let weight = entry["weight"].as_u64().unwrap_or(1);
            let item = text(&entry["name"]).to_owned();
            (item, bound("min"), bound("max"), weight)
        })
        .collect();
    found.sort();
    found
}

/// The same of the contract's facts.
fn wanted<'a>(facts: impl Iterator<Item = &'a Value>) -> Vec<(String, u64, u64, u64)> {
    let mut found: Vec<_> = facts
        .map(|fact| {
            let number = |key: &str| fact[key].as_u64().unwrap();
            let item = text(&fact["item"]).to_owned();
            (item, number("min"), number("max"), number("weight"))
        })
        .collect();
    found.sort();
    found
}

/// The chests a condition of loot names, without `minecraft:chests/`.
fn chests(condition: &Value) -> Vec<String> {
    match condition["terms"].as_array() {
        Some(terms) => terms.iter().flat_map(chests).collect(),
        None => {
            let id = text(&condition["loot_table_id"]);
            vec![id.strip_prefix("minecraft:chests/").unwrap().to_owned()]
        }
    }
}

#[test]
fn chests_have_the_originals_loot() {
    let mut ours = BTreeMap::new();
    for file in files(&path(&format!("{DATA}/loot_modifiers")), "json") {
        let modifier: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let table = text(&modifier["table"]).strip_prefix(MOD).unwrap();
        let table = json(&format!("{DATA}/loot_table/{table}.json"));
        for chest in chests(&modifier["condition"]) {
            let found: Vec<_> = list(&table["pools"])
                .iter()
                .filter(|pool| {
                    pool["condition"].is_null() || chests(&pool["condition"]).contains(&chest)
                })
                .flat_map(drops)
                .collect();
            assert_eq!(ours.insert(chest, found), None);
        }
    }
    let entries = contract("chest_loot")["entries"].take();
    let mut expected: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for fact in list(&entries) {
        let chest = text(&fact["chest"]).to_owned();
        expected.entry(chest).or_default().push(fact);
    }
    let expected: BTreeMap<_, _> = expected
        .into_iter()
        .map(|(chest, facts)| (chest, wanted(facts.into_iter())))
        .collect();
    assert_eq!(expected.len(), 8);
    assert_eq!(ours, expected);
}

/// How often a chest drew in the original's game, and what the game's own items weighed together there: the empty
/// entry stands for them. Those lists are not in the archive: from memory (`ChestGenHooks`, 1.4.7).
#[test]
fn chests_draw_as_often_as_in_the_originals_game() {
    let mut ours = BTreeMap::new();
    for file in files(&path(&format!("{DATA}/loot_table/inject")), "json") {
        let name = file.file_stem().unwrap().to_str().unwrap().to_owned();
        let table: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        for pool in list(&table["pools"]) {
            let chest = match &pool["condition"] {
                Value::Null => name.clone(),
                condition => chests(condition).join(" "),
            };
            let rolls = &pool["rolls"];
            let bound = |which: &str| rolls.as_u64().or_else(|| rolls[which].as_u64()).unwrap();
            let empty: Vec<_> = list(&pool["entries"])
                .iter()
                .filter(|entry| entry["type"] == "minecraft:empty")
                .map(|entry| entry["weight"].as_u64().unwrap())
                .collect();
            let draws = (bound("min"), bound("max"), empty);
            assert_eq!(ours.insert(chest, draws), None);
        }
    }
    let expected = [
        ("dungeon", 8, 8, 951),
        ("abandoned_mineshaft", 3, 6, 76),
        ("desert_pyramid", 2, 6, 67),
        ("jungle_temple", 2, 6, 67),
        ("stronghold_corridor", 2, 3, 95),
        ("stronghold_library", 1, 4, 44),
        ("stronghold_crossing", 1, 4, 62),
        ("blacksmith", 3, 8, 88),
    ];
    let expected: BTreeMap<_, _> = expected
        .into_iter()
        .map(|(chest, min, max, empty)| (chest.to_owned(), (min, max, vec![empty])))
        .collect();
    assert_eq!(ours, expected);
}

#[test]
fn the_wizard_towers_chest_has_the_originals_weights() {
    let facts = contract("wizard_tower")["facts"]["a"]["loot"].take();
    let table = json(&format!("{DATA}/loot_table/chests/wizard_tower.json"));
    assert_eq!(list(&table["pools"]).len(), 1);
    assert_eq!(drops(&table["pools"][0]), wanted(list(&facts).iter()));
}

#[test]
fn natural_spawns_have_the_originals_weight_and_group() {
    let facts = contract("mobs")["facts"]["a"]["spawns"].take();
    let mut seen = 0;
    for file in files(&path(&format!("{DATA}/neoforge/biome_modifier")), "json") {
        let file: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        if file["type"] != "neoforge:add_spawns" {
            continue;
        }
        let spawn = &file["spawners"];
        let fact = list(&facts).iter().find(|f| f["entity"] == spawn["type"]);
        let fact = fact.unwrap_or_else(|| panic!("{spawn}"));
        assert_eq!(spawn["weight"], fact["weight"], "{spawn}");
        assert_eq!(spawn["minCount"], fact["min_group"], "{spawn}");
        assert_eq!(spawn["maxCount"], fact["max_group"], "{spawn}");
        seen += 1;
    }
    assert_eq!(seen, 2);
    assert_eq!(list(&facts).len(), 2);
}

/// The mound's and the hilltop's chest draw from the dungeon's own list (`WorldGenMound:2503`,
/// `WorldGenHilltopStones:79-85`: twice), so with the same weights.
#[test]
fn chests_of_our_structures_hold_the_dungeons_list() {
    for (chest, times) in [("burial_mound", 1), ("hilltop_stones", 2)] {
        let table = json(&format!("{DATA}/loot_table/chests/{chest}.json"));
        for list_of in [
            "minecraft:chests/simple_dungeon",
            "thaumrust_3:inject/dungeon",
        ] {
            let rolls: Vec<_> = list(&table["pools"])
                .iter()
                .filter(|pool| pool["entries"][0]["value"] == list_of)
                .map(|pool| pool["rolls"].as_u64())
                .collect();
            assert_eq!(rolls, [Some(times)], "{chest}: {list_of}");
        }
    }
}

/// `RenderGolemBase:19`, `RenderFireBat:13`, `RenderWisp:14`, `ClientProxy:237`; the angry zombie has the game's own
/// renderer, and keeps the shadow of its template.
#[test]
fn mobs_have_the_originals_shadows() {
    for (mob, radius) in [
        ("straw_golem", Some(0.25)),
        ("wood_golem", Some(0.25)),
        ("tallow_golem", Some(0.25)),
        ("clay_golem", Some(0.25)),
        ("stone_golem", Some(0.25)),
        ("advanced_clay_golem", Some(0.25)),
        ("advanced_stone_golem", Some(0.25)),
        ("iron_golem_guardian", Some(0.25)),
        ("firebat", Some(0.25)),
        ("wisp", Some(0.0)),
        ("giant_angry_zombie", Some(0.5)),
        ("angry_zombie", None),
    ] {
        let entity = json(&format!("{DATA}/horizon/entity_type/{mob}.json"));
        assert_eq!(entity["shadow_radius"].as_f64(), radius, "{mob}");
    }
}

/// `BlockCrucibleRenderer:18-22`: a block's icon is seen from the south west in the original, so that the pipe in the
/// north is at the back left, and the alembic stands 0.2 east and 0.25 below a block's place.
#[test]
fn the_alembics_icon_stands_as_in_the_original() {
    let model = json("content/assets/thaumrust_3/models/block/arcane_alembic.json");
    let gui = &model["display"]["gui"];
    let numbers = |key: &str| -> Vec<f64> {
        let found = list(&gui[key]).iter();
        found.map(|it| it.as_f64().unwrap()).collect()
    };
    assert_eq!(numbers("rotation"), [30.0, 45.0, 0.0]);
    assert_eq!(numbers("scale"), [0.625; 3]);
    let (tilt, turn) = (30_f64.to_radians(), 45_f64.to_radians());
    let (east, up) = (0.2 * 10.0, -0.25 * 10.0);
    let (right, near) = (east * turn.cos(), -east * turn.sin());
    let wanted = [
        right,
        up * tilt.cos() - near * tilt.sin(),
        up * tilt.sin() + near * tilt.cos(),
    ];
    for (ours, wanted) in numbers("translation").into_iter().zip(wanted) {
        assert!((ours - wanted).abs() < 0.001, "{ours} for {wanted}");
    }
}

/// The game's zombies and phantoms give 5; a multiplier is times that.
#[test]
fn a_giant_gives_15_experience_an_angry_zombie_and_a_wisp_5() {
    for (mob, template, times) in [
        ("angry_zombie", "minecraft:zombie", 1.0),
        ("giant_angry_zombie", "minecraft:zombie", 3.0),
        ("wisp", "minecraft:phantom", 1.0),
    ] {
        let entity = json(&format!("{DATA}/horizon/entity_type/{mob}.json"));
        assert_eq!(entity["template"], template, "{mob}");
        let multiplier = &entity["experience_multiplier"];
        assert_eq!(multiplier.as_f64().unwrap_or(1.0), times, "{mob}");
    }
}

/// `EntityGiantBrainyZombie`'s rare drop: one of four, as often as a zombie's, and only for a player.
#[test]
fn a_giants_rare_drop_is_one_of_four() {
    let table = json(&format!(
        "{DATA}/loot_table/entities/giant_angry_zombie.json"
    ));
    let pool = list(&table["pools"]).last().unwrap();
    let items: Vec<_> = drops(pool);
    let expected = [
        "minecraft:carrot",
        "minecraft:potato",
        "thaumrust_3:amber",
        "thaumrust_3:thaumium_ingot",
    ];
    assert_eq!(items, expected.map(|item| (item.to_owned(), 1, 1, 1)));
    assert_eq!(pool["rolls"], 1);
    let terms = list(&pool["condition"]["terms"]);
    assert!(
        terms
            .iter()
            .any(|t| t["type"] == "minecraft:killed_by_player")
    );
    assert!(terms.iter().any(|t| t["unenchanted_chance"] == 0.025));
}

/// The sharpness, knockback, looting and unbreaking of 26.4.1 ask for these two tags.
#[test]
fn the_sword_of_the_zephyr_takes_a_swords_enchantments() {
    for tag in ["melee_weapon", "durability"] {
        let tag = json(&format!(
            "content/data/minecraft/tags/item/enchantable/{tag}.json"
        ));
        assert!(list(&tag["values"]).contains(&json!("thaumrust_3:sword_of_the_zephyr")));
    }
}

/// `TileMirror#transport`:140-150.
#[test]
fn what_leaves_a_mirror_cannot_be_picked_up_for_20_ticks() {
    assert_eq!(EXIT_DELAY, 20);
}
