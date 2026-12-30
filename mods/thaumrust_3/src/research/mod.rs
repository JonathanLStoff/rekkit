//! Research: the entries and the list of them.

pub mod book;
pub mod entries_a;
pub mod entries_b;
pub mod entries_c;
pub mod entries_d;
pub mod entry;
pub mod hash_order;
pub mod known;
pub mod list;
pub mod notes;

use entry::{Entry, Metal};
use list::ResearchList;

/// Every research of the mod.
pub const TABLES: [&[Entry]; 4] = [
    entries_a::ENTRIES,
    entries_b::ENTRIES,
    entries_c::ENTRIES,
    entries_d::ENTRIES,
];

/// The research list of a game that has these metals of other mods.
pub fn research_list(found: &[Metal]) -> ResearchList {
    ResearchList::build(&TABLES, found).expect("the tables are checked by a test")
}

#[cfg(test)]
mod tests {
    use super::known::Known;
    use super::*;
    use crate::recipes::book::{RecipeBook, TYPES};
    use serde_json::Value;
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    fn in_mod(path: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
    }

    fn json(path: &Path) -> Value {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"))
    }

    fn contract(name: &str) -> Value {
        json(&in_mod(&format!(
            "../../planning/mods/thaumrust_3.contract/{name}.json"
        )))
    }

    /// The mod's own recipe files of the three types, by path.
    fn recipe_files() -> Vec<(String, Value)> {
        let mut folders = vec![in_mod("content/data/thaumrust_3/recipe")];
        let mut files = Vec::new();
        while let Some(folder) = folders.pop() {
            for file in std::fs::read_dir(folder).unwrap() {
                let path = file.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let recipe = json(&path);
                    if recipe["type"].as_str().is_some_and(|t| TYPES.contains(&t)) {
                        files.push((path.display().to_string(), recipe));
                    }
                }
            }
        }
        files
    }

    #[test]
    fn the_list_has_every_research_of_the_original_with_its_texts() {
        let list = research_list(&Metal::ALL);
        let facts = contract("research_book")["facts"]["b"]["research"].clone();
        let facts = facts.as_object().unwrap();
        let ours: BTreeSet<_> = list.iter().map(|e| e.key).collect();
        let theirs: BTreeSet<_> = facts.keys().map(String::as_str).collect();
        assert_eq!(list.len(), 85);
        assert_eq!(ours, theirs);
        for entry in list.iter() {
            let (key, fact) = (entry.key, &facts[entry.key]);
            assert!(!list.name(key).is_empty(), "{key}");
            assert_eq!(list.name(key), fact["name"], "{key}");
            assert_eq!(entry.popup_text(), fact["popup"], "{key}");
            let long = entry.long_text().chars().count();
            assert_eq!(long as u64, fact["long_text_chars"], "{key}");
        }
        assert_eq!(research_list(&[]).len(), 81);
    }

    #[test]
    fn a_first_login_unlocks_the_contracts_18() {
        let facts = contract("research_progress")["facts"]["a"]["auto_unlocked"].clone();
        let expected: BTreeSet<_> = facts
            .as_array()
            .unwrap()
            .iter()
            .map(|key| key.as_str().unwrap())
            .collect();
        assert_eq!(expected.len(), 18);
        for metals in [&[][..], &Metal::ALL] {
            let new = Known::default().unlock_auto(&research_list(metals));
            assert_eq!(new.len(), 18);
            assert_eq!(BTreeSet::from_iter(new), expected);
        }
    }

    #[test]
    fn the_mods_recipes_and_research_find_each_other() {
        let list = research_list(&Metal::ALL);
        let files = recipe_files();
        let (book, refused) = RecipeBook::load(files.iter().map(|(id, json)| (&**id, json)));
        assert_eq!(refused, []);
        let mut grid = 0;
        let mut crucible = 0;
        for entry in list.iter() {
            for recipe in book.grid_recipes_for_research(entry.key) {
                grid += 1;
                let item = &recipe.output().item_id;
                assert!(list.get(book.research_of(item)).is_some(), "{item}");
            }
            for recipe in book.crucible_recipes_for_research(entry.key) {
                crucible += 1;
                let item = &recipe.output.item_id;
                assert!(list.get(book.reference_of(item)).is_some(), "{item}");
            }
        }
        // A recipe left over names a research that is not in the list.
        let locked = book.grid_recipes().filter(|r| !r.research().is_empty());
        assert_eq!(grid, locked.count());
        assert_eq!(crucible, book.crucible_recipes().len());
        assert!(grid > 0);
        assert!(crucible > 0);
    }
}
