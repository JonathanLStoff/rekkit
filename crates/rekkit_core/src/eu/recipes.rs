//! What the machines make of an item. The table is written by InrustrialCraft 2's `gen_recipes.py`.

use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

/// `input` is an item id, or a tag with a `#` before it.
#[derive(Debug, Deserialize)]
pub struct Recipe {
    pub input: String,
    pub input_count: u32,
    pub output: String,
    pub output_count: u32,
}

/// The machines that work from a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    Macerator,
    Extractor,
    Compressor,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Table {
    macerator: Vec<Recipe>,
    extractor: Vec<Recipe>,
    compressor: Vec<Recipe>,
    recycler_blacklist: HashSet<String>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    // The file is part of the crate: one that does not parse is a fault of the build.
    serde_json::from_str(include_str!("recipes.json")).expect("recipes.json")
});

/// `getResultFor`: the recipe for `count` of `item`; `tagged` tells whether it is in a tag.
pub fn find(
    list: List,
    item: &str,
    count: u32,
    tagged: &dyn Fn(&str) -> bool,
) -> Option<&'static Recipe> {
    let recipes = match list {
        List::Macerator => &TABLE.macerator,
        List::Extractor => &TABLE.extractor,
        List::Compressor => &TABLE.compressor,
    };
    recipes.iter().find(|recipe| {
        recipe.input_count <= count
            && match recipe.input.strip_prefix('#') {
                Some(tag) => tagged(tag),
                None => recipe.input == item,
            }
    })
}

/// Whether the recycler never makes scrap of `item`.
pub fn never_scrap(item: &str) -> bool {
    TABLE.recycler_blacklist.contains(item)
}
