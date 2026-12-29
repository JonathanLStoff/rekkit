//! The eight plates' data files against the outline (sections 2.4, 6 and 7): blocks, names, loot,
//! faces and recipes. Who presses a plate and what it powers is tested in `hooks/src/plate.rs` and
//! by the contract's scenarios.

use oxidized_pressure_plates::MOD_ID;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

struct Plate {
    id: &'static str,
    name: &'static str,
    top: &'static str,
    /// The bottom and the four sides.
    rest: &'static str,
    shrouded: bool,
}

const fn plate(
    id: &'static str,
    name: &'static str,
    top: &'static str,
    rest: &'static str,
    shrouded: bool,
) -> Plate {
    Plate {
        id,
        name,
        top,
        rest,
        shrouded,
    }
}

const OBSIDIAN: &str = "obsidian";
const MOSSY: &str = "mossy_cobblestone";
const WOOL: &str = "white_wool";

const PLAIN: &str = "Pressure Plate";
const SHROUDED: &str = "Pressure Plate (Shrouded)";
const SILENT: &str = "Pressure Plate (Silent)";
const BOTH: &str = "Pressure Plate (Shrouded, Silent)";

#[rustfmt::skip]
const PLATES: [Plate; 8] = [
    plate("obsidian_pressure_plate", PLAIN, OBSIDIAN, OBSIDIAN, false),
    plate("shrouded_obsidian_pressure_plate", SHROUDED, OBSIDIAN, OBSIDIAN, true),
    plate("silent_obsidian_pressure_plate", SILENT, OBSIDIAN, WOOL, false),
    plate("shrouded_silent_obsidian_pressure_plate", BOTH, OBSIDIAN, WOOL, true),
    plate("mossy_pressure_plate", PLAIN, MOSSY, MOSSY, false),
    plate("shrouded_mossy_pressure_plate", SHROUDED, MOSSY, MOSSY, true),
    plate("silent_mossy_pressure_plate", SILENT, MOSSY, WOOL, false),
    plate("shrouded_silent_mossy_pressure_plate", BOTH, MOSSY, WOOL, true),
];

fn content() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("content")
}

fn assets() -> PathBuf {
    content().join("assets").join(MOD_ID)
}

fn data() -> PathBuf {
    content().join("data").join(MOD_ID)
}

fn read(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The names of the files in a folder, without the extension.
fn names(folder: &Path) -> BTreeSet<String> {
    let files = std::fs::read_dir(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    files
        .map(|file| file.unwrap().path())
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_string())
        .collect()
}

fn ours(id: &str) -> String {
    format!("{MOD_ID}:{id}")
}

/// What the mod adds to the block atlas.
fn atlas_sources() -> Vec<Value> {
    let atlas = read(&content().join("assets/minecraft/atlases/blocks.json"));
    atlas["sources"].as_array().expect("sources").clone()
}

/// Every file under a folder, at any depth.
fn files_under(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let mut files = Vec::new();
    for path in entries.map(|entry| entry.unwrap().path()) {
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

/// Checks the box and the six face textures of a model.
fn check_model(plate: &Plate, name: &str, bounds: [[f64; 3]; 2], texture: impl Fn(&str) -> String) {
    let model = read(&assets().join(format!("models/{name}.json")));
    let elements = model["elements"].as_array().expect(name);
    assert_eq!(elements.len(), 1, "{name}: one box");
    for (corner, expected) in ["from", "to"].into_iter().zip(bounds) {
        let found: Vec<f64> = serde_json::from_value(elements[0][corner].clone()).expect(name);
        assert_eq!(found, expected, "{name}: {corner}");
    }
    let faces = elements[0]["faces"].as_object().expect(name);
    assert_eq!(faces.len(), 6, "{name}: six faces");
    for (face, entry) in faces {
        let slot = entry["texture"].as_str().expect(name);
        let slot = slot.strip_prefix('#').expect(name);
        let expected = texture(if face == "up" { plate.top } else { plate.rest });
        assert_eq!(model["textures"][slot], json!(expected), "{name}: {face}");
        if expected.starts_with(&ours("")) {
            let listed = atlas_sources()
                .iter()
                .filter(|source| source["sprite"] == json!(expected))
                .count();
            assert_eq!(listed, 1, "{name}: atlas entries for {expected}");
        }
    }
}

#[test]
fn there_are_exactly_the_eight_plates() {
    let ids: BTreeSet<String> = PLATES.iter().map(|plate| plate.id.to_string()).collect();
    for folder in [
        data().join("horizon/block"),
        data().join("loot_table/blocks"),
        assets().join("blockstates"),
        assets().join("items"),
        assets().join("models/item"),
    ] {
        assert_eq!(names(&folder), ids, "{}", folder.display());
    }
}

#[test]
fn blocks_are_thin_plates_without_collision() {
    for Plate { id, .. } in &PLATES {
        let block = read(&data().join(format!("horizon/block/{id}.json")));
        assert_eq!(block["item"], json!(true), "{id}: has an item");
        assert_eq!(block["properties"]["requires_tool"], json!(true), "{id}");
        let powered = &block["state_properties"]["powered"];
        assert_eq!(powered["type"], "boolean", "{id}");
        assert_eq!(block["default_state"]["powered"], "false", "{id}");
        assert_eq!(block["collision_shapes"]["default"], json!([]), "{id}");
        for (powered, height) in [("false", 1.0), ("true", 0.5)] {
            let shape = block["shapes"]["values"][powered].clone();
            let shape: Vec<Vec<f64>> = serde_json::from_value(shape).expect(id);
            let pixels: Vec<f64> = shape.iter().flatten().map(|edge| edge * 16.0).collect();
            let expected = [1.0, 0.0, 1.0, 15.0, height, 15.0];
            assert_eq!(pixels, expected, "{id}: powered={powered}");
        }
    }
}

#[test]
fn a_pickaxe_mines_every_plate() {
    let tag = read(&content().join("data/minecraft/tags/block/mineable/pickaxe.json"));
    let tagged: BTreeSet<String> = serde_json::from_value(tag["values"].clone()).unwrap();
    assert_eq!(tagged, PLATES.iter().map(|plate| ours(plate.id)).collect());
}

#[test]
fn every_plate_drops_one_of_itself() {
    for Plate { id, .. } in &PLATES {
        let table = read(&data().join(format!("loot_table/blocks/{id}.json")));
        assert_eq!(table["type"], "minecraft:block", "{id}");
        let pools = table["pools"].as_array().expect(id);
        assert_eq!(pools.len(), 1, "{id}");
        assert_eq!(pools[0]["rolls"].as_f64(), Some(1.0), "{id}");
        let entries = json!([{ "type": "minecraft:item", "name": ours(id) }]);
        assert_eq!(pools[0]["entries"], entries, "{id}");
    }
}

#[test]
fn every_plate_has_the_originals_name() {
    let lang = read(&assets().join("lang/en_us.json"));
    for Plate { id, name, .. } in &PLATES {
        let key = format!("block.{MOD_ID}.{id}");
        assert_eq!(lang[&key], json!(name), "{id}");
    }
}

#[test]
fn block_models_have_the_shape_and_faces_up_and_pressed() {
    for plate in &PLATES {
        let id = plate.id;
        let states = read(&assets().join(format!("blockstates/{id}.json")));
        let variants = states["variants"].as_object().expect(id);
        assert_eq!(variants.len(), 2, "{id}");
        for (state, suffix, height) in [("powered=false", "", 1.0), ("powered=true", "_down", 0.5)]
        {
            let name = format!("block/{id}{suffix}");
            assert_eq!(variants[state]["model"], json!(ours(&name)), "{id}");
            let bounds = [[1.0, 0.0, 1.0], [15.0, height, 15.0]];
            check_model(plate, &name, bounds, |vanilla| {
                if plate.shrouded {
                    ours(&format!("block/shrouded_{vanilla}"))
                } else {
                    format!("minecraft:block/{vanilla}")
                }
            });
        }
    }
}

#[test]
fn item_models_are_the_thicker_plate_with_the_same_faces() {
    for plate in &PLATES {
        let name = format!("item/{}", plate.id);
        let item = read(&assets().join(format!("items/{}.json", plate.id)));
        assert_eq!(item["model"]["model"], json!(ours(&name)), "{name}");
        let bounds = [[0.0, 6.0, 0.0], [16.0, 10.0, 16.0]];
        // A shrouded item is less clear than the block, so it has sprites of its own.
        check_model(plate, &name, bounds, |vanilla| {
            if plate.shrouded {
                ours(&format!("block/shrouded_{vanilla}_item"))
            } else {
                format!("minecraft:block/{vanilla}")
            }
        });
    }
}

#[test]
fn the_atlas_makes_the_six_shrouded_sprites_from_the_games_textures() {
    let mut expected = Vec::new();
    for vanilla in [OBSIDIAN, MOSSY, WOOL] {
        for (suffix, alpha) in [("", 28), ("_item", 128)] {
            expected.push(json!({
                "type": ours("faded"),
                "texture": format!("minecraft:block/{vanilla}"),
                "sprite": ours(&format!("block/shrouded_{vanilla}{suffix}")),
                "alpha": alpha,
            }));
        }
    }
    assert_eq!(atlas_sources(), expected);
}

#[test]
fn every_shrouded_sprite_a_model_names_is_in_the_atlas_once() {
    let mut named = BTreeSet::new();
    for path in files_under(&assets().join("models")) {
        let model = read(&path);
        let textures = model["textures"].as_object().expect("textures");
        for sprite in textures.values().map(|sprite| sprite.as_str().unwrap()) {
            if sprite.starts_with(&ours("block/shrouded_")) {
                named.insert(sprite.to_string());
            }
        }
    }
    let mut listed: Vec<String> = atlas_sources()
        .iter()
        .map(|source| source["sprite"].as_str().expect("sprite").to_string())
        .collect();
    listed.sort();
    assert_eq!(listed, named.into_iter().collect::<Vec<_>>());
}

#[test]
fn the_mod_ships_no_picture() {
    let pictures: Vec<PathBuf> = files_under(&content())
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        })
        .collect();
    assert!(pictures.is_empty(), "{pictures:?}");
}

/// Checks a shaped recipe's grid, each key replaced by its ingredient, and its result.
fn check_shaped(result: &str, expected: &[&[&str]]) {
    let recipe = read(&data().join(format!("recipe/{result}.json")));
    assert_eq!(recipe["type"], "minecraft:crafting_shaped", "{result}");
    let made = json!({ "count": 1, "id": ours(result) });
    assert_eq!(recipe["result"], made, "{result}");
    let rows: Vec<String> = serde_json::from_value(recipe["pattern"].clone()).expect(result);
    let ingredient = |key: char| recipe["key"][key.to_string()].as_str().expect(result);
    let grid: Vec<Vec<&str>> = rows
        .iter()
        .map(|row| row.chars().map(ingredient).collect())
        .collect();
    assert_eq!(grid, expected, "{result}");
}

#[test]
fn the_eight_crafting_recipes() {
    let (quartz, glow) = ("minecraft:quartz", "minecraft:glowstone_dust");
    for (kind, stone) in [
        ("obsidian", "minecraft:obsidian"),
        ("mossy", "minecraft:mossy_cobblestone"),
    ] {
        let plain = format!("{kind}_pressure_plate");
        let silent = format!("silent_{plain}");
        check_shaped(&plain, &[&[stone, stone]]);
        check_shaped(&silent, &[&[&ours(&plain)], &["#minecraft:wool"]]);
        for inner in [plain, silent] {
            check_shaped(
                &format!("shrouded_{inner}"),
                &[
                    &[quartz, glow, quartz],
                    &[glow, &ours(&inner), glow],
                    &[quartz, glow, quartz],
                ],
            );
        }
    }
}

#[test]
fn the_six_smelting_recipes_give_the_plain_plate_back() {
    for kind in ["obsidian", "mossy"] {
        let plain = format!("{kind}_pressure_plate");
        for variant in ["silent", "shrouded", "shrouded_silent"] {
            let from = format!("{variant}_{plain}");
            let recipe = read(&data().join(format!("recipe/{plain}_from_smelting_{from}.json")));
            assert_eq!(recipe["type"], "minecraft:smelting", "{from}");
            assert_eq!(recipe["ingredient"], json!(ours(&from)), "{from}");
            let made = json!({ "count": 1, "id": ours(&plain) });
            assert_eq!(recipe["result"], made, "{from}");
            assert_eq!(recipe["cookingtime"], json!(200), "{from}");
            assert_eq!(recipe["experience"].as_f64(), Some(0.0), "{from}");
        }
    }
}

#[test]
fn there_are_fourteen_recipes_and_no_other() {
    assert_eq!(names(&data().join("recipe")).len(), 14);
}
