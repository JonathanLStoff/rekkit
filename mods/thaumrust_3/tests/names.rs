//! Every name a player can see has an entry in the language file: the game shows the raw key of one that has none.

use serde_json::Value;
use std::path::{Path, PathBuf};

const DATA: &str = "content/data/thaumrust_3";
const LANG: &str = "content/assets/thaumrust_3/lang/en_us.json";

fn path(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn json(file: &Path) -> Value {
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// The JSON files under a folder, at any depth; none when the mod has no such folder.
fn files(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else if path.extension().is_some_and(|e| e == "json") {
            found.push(path);
        }
    }
    found
}

/// The names of the files of one registry.
fn ids(folder: &str) -> Vec<String> {
    let files = files(&path(&format!("{DATA}/{folder}")));
    let stems = files.iter().map(|file| file.file_stem().unwrap());
    stems
        .map(|stem| stem.to_str().unwrap().to_owned())
        .collect()
}

/// Every string under one of these fields, at any depth.
fn strings(value: &Value, fields: &[&str], found: &mut Vec<String>) {
    match value {
        Value::Object(object) => {
            for (field, value) in object {
                match value {
                    Value::String(text) if fields.contains(&field.as_str()) => {
                        found.push(text.clone());
                    }
                    _ => strings(value, fields, found),
                }
            }
        }
        Value::Array(values) => values.iter().for_each(|v| strings(v, fields, found)),
        _ => {}
    }
}

/// The profession the hooks register; no data file has it.
fn wizard() -> String {
    let code = std::fs::read_to_string(path("hooks/src/glue/worldgen/villager.rs")).unwrap();
    let (_, rest) = code.split_once("const WIZARD: &str = \"").expect("WIZARD");
    rest.split('"').next().unwrap().to_owned()
}

#[test]
fn every_name_a_player_sees_is_in_the_language_file() {
    let mut keys = vec![format!("entity.minecraft.villager.{}", wizard())];
    let enchantments = ids("enchantment");
    let mobs = ids("horizon/entity_type");
    assert!(!enchantments.is_empty() && !mobs.is_empty());
    keys.extend(
        enchantments
            .iter()
            .map(|id| format!("enchantment.thaumrust_3.{id}")),
    );
    keys.extend(mobs.iter().map(|id| format!("entity.thaumrust_3.{id}")));
    for effect in ids("horizon/mob_effect") {
        keys.push(format!("effect.thaumrust_3.{effect}"));
    }
    for file in files(&path(&format!("{DATA}/damage_type"))) {
        let damage = json(&file);
        let id = damage["message_id"].as_str().expect("message_id");
        keys.push(format!("death.attack.{id}"));
        keys.push(format!("death.attack.{id}.player"));
    }
    for file in files(&path(&format!("{DATA}/horizon/creative_tab"))) {
        keys.push(json(&file)["title"].as_str().expect("title").to_owned());
    }
    let mut written = Vec::new();
    for file in files(&path("content")) {
        strings(&json(&file), &["translate", "subtitle"], &mut written);
    }
    // A key of the game's own is in the game's language file.
    keys.extend(written.into_iter().filter(|key| !key.contains("minecraft")));

    let lang = json(&path(LANG));
    let named = |key: &String| lang[key].as_str().is_some_and(|name| !name.is_empty());
    let missing: Vec<_> = keys.iter().filter(|key| !named(key)).collect();
    assert!(missing.is_empty(), "no entry in {LANG}: {missing:#?}");
}
