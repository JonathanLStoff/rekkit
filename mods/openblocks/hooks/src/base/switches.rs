//! Hands the game the recipe filter of what `ox::base::switches` has off. The game asks at the start of
//! a world and at every `/reload`.

use mod_api::serde_json::{Value, json};
use mod_api::*;
use ox::base::config::{Settings, settings};

const FILE: &str = "recipe_filter/openblocks:switches";

pub fn data_pack_files(event: &mut DataPackFilesEvent<'_>) {
    if let Some(filter) = recipe_filter(&settings()) {
        let text = filter.to_string();
        event.files.push((FILE.to_owned(), text.into_bytes()));
    }
}

const SPONGE: &str = "openblocks:sponge";
const IMAGINARY: &str = "openblocks:imaginary";
const EMPTY_MAP: &str = "openblocks:empty_map";

/// The recipes whose files name no item, as code makes what comes out, and what each is about. Of the
/// two kinds of glasses `crayon_glasses` makes, the code itself leaves out the one that is off.
const MADE_IN_CODE: [(&str, &[&str]); 6] = [
    ("openblocks:crayon_mix", &[IMAGINARY]),
    ("openblocks:crayon_glasses", &[IMAGINARY]),
    ("openblocks:epic_eraser_wipe", &["openblocks:epic_eraser"]),
    ("openblocks:golden_eye_recharge", &["openblocks:golden_eye"]),
    (
        "openblocks:map_clone",
        &[EMPTY_MAP, "openblocks:height_map"],
    ),
    ("openblocks:map_resize", &[EMPTY_MAP]),
];

/// The engine's recipe filter for these settings; None when every recipe stays. It goes over the
/// recipes of all mods and packs, so nothing makes a thing that is off, and nothing takes it.
fn recipe_filter(settings: &Settings) -> Option<Value> {
    let switches = &settings.switches;
    let mut filters = Vec::new();
    if !switches.has(SPONGE) {
        // The original has another squeegee then.
        filters.push(json!({
            "id": "openblocks:squeegee",
            "replace_input": { "from": SPONGE, "to": "#c:slime_balls" },
        }));
    }
    for id in switches.off() {
        filters.push(json!({ "output": id, "remove": true }));
        filters.push(json!({ "input": id, "remove": true }));
    }
    for (recipe, needs) in MADE_IN_CODE {
        if !needs.iter().all(|id| switches.has(id)) {
            filters.push(json!({ "id": recipe, "remove": true }));
        }
    }
    if settings.features.flim_flam_enchantment_id <= 0 {
        filters.push(json!({ "id": "openblocks:flim_flam_book_*", "remove": true }));
    }
    (!filters.is_empty()).then(|| json!({ "filters": filters }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ox::base::switches::{SWITCHES, Switches};
    use std::path::PathBuf;

    fn files(folder: &str) -> Vec<(String, Value)> {
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content/data/openblocks");
        let files = std::fs::read_dir(data.join(folder)).unwrap();
        let read = |path: PathBuf| {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).unwrap();
            (name, serde_json::from_str(&text).unwrap())
        };
        files.map(|file| read(file.unwrap().path())).collect()
    }

    fn without(ids: &[&str]) -> Settings {
        Settings {
            switches: Switches::read(|switch| Some(!ids.contains(&switch.id))),
            ..Settings::default()
        }
    }

    fn filters(settings: &Settings) -> Vec<Value> {
        let filter = recipe_filter(settings).unwrap();
        filter["filters"].as_array().unwrap().clone()
    }

    #[test]
    fn a_recipe_made_in_code_is_named_here() {
        let mut named: Vec<_> = MADE_IN_CODE.map(|(recipe, _)| recipe).into();
        named.sort_unstable();
        let mut in_code: Vec<_> = files("recipe")
            .into_iter()
            .filter(|(_, recipe)| recipe["type"].as_str().unwrap().starts_with("openblocks:"))
            .map(|(name, _)| format!("openblocks:{name}"))
            .collect();
        in_code.sort_unstable();
        assert_eq!(named, in_code);
        for id in MADE_IN_CODE.iter().flat_map(|(_, needs)| *needs) {
            assert!(SWITCHES.iter().any(|one| one.id == *id), "{id}");
        }
    }

    #[test]
    fn the_filter_takes_what_makes_or_takes_the_thing() {
        assert_eq!(recipe_filter(&Settings::default()), None);
        assert_eq!(
            filters(&without(&["openblocks:height_map"])),
            [
                json!({ "output": "openblocks:height_map", "remove": true }),
                json!({ "input": "openblocks:height_map", "remove": true }),
                json!({ "id": "openblocks:map_clone", "remove": true }),
            ]
        );
    }

    #[test]
    fn without_the_sponge_a_squeegee_is_made_of_slime() {
        let first = &filters(&without(&[SPONGE]))[0];
        assert_eq!(first["id"], "openblocks:squeegee");
        assert_eq!(first["replace_input"]["to"], "#c:slime_balls");
        let all = files("recipe");
        let (_, squeegee) = all.iter().find(|(name, _)| name == "squeegee").unwrap();
        assert_eq!(squeegee["key"]["s"], SPONGE);
    }

    #[test]
    fn no_bad_luck_no_books_of_it() {
        let mut settings = Settings::default();
        settings.features.flim_flam_enchantment_id = 0;
        assert_eq!(
            filters(&settings),
            [json!({ "id": "openblocks:flim_flam_book_*", "remove": true })]
        );
    }
}
