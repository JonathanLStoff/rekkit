//! The pictures the mod names in its code. The game draws nothing for a name it does not know, so a wrong one
//! is only seen in the game.

use std::fs;
use std::path::{Path, PathBuf};

const OURS: &str = "thaumrust_3:gui/";

fn mod_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn sources(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|end| end == "rs") {
            into.push(path);
        }
    }
}

/// Is it `namespace:path`, and not a sentence or a format of one?
fn is_id(text: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-./".contains(c);
    text.split_once(':').is_some_and(|(space, path)| {
        !space.is_empty() && !path.is_empty() && space.chars().all(plain) && path.chars().all(plain)
    })
}

/// Every id between quotes in the glue and in the logic it draws from, with its file.
fn ids() -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    for dir in ["hooks/src", "src"] {
        sources(&mod_dir().join(dir), &mut files);
    }
    let mut ids = Vec::new();
    for file in files {
        let code = fs::read_to_string(&file).unwrap();
        for line in code.lines() {
            let found = line.split('"').filter(|text| is_id(text));
            ids.extend(found.map(|id| (file.clone(), id.to_owned())));
        }
    }
    ids
}

#[test]
fn no_picture_is_named_by_its_file() {
    for (file, id) in ids() {
        let by_file = id.contains("textures/") || id.ends_with(".png");
        assert!(!by_file, "{id} in {}", file.display());
    }
}

#[test]
fn every_window_picture_of_ours_exists() {
    let textures = mod_dir().join("content/assets/thaumrust_3/textures/gui");
    let mut seen = 0;
    for (file, id) in ids() {
        // One that ends in a slash is only the start of a name.
        let Some(name) = id.strip_prefix(OURS).filter(|name| !name.is_empty()) else {
            continue;
        };
        if name.ends_with('/') {
            continue;
        }
        let picture = textures.join(format!("{name}.png"));
        assert!(picture.is_file(), "{id} in {}", file.display());
        seen += 1;
    }
    assert!(
        seen > 10,
        "only {seen} names found: does the search still work?"
    );
}
