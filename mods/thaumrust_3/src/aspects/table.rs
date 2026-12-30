//! The object to aspects table (`ThaumcraftApi#registerObjectTag` and
//! `#registerComplexObjectTag`), read from `data/thaumrust_3/item_aspects/*.json`.
//!
//! A file is a list of entries:
//!
//! ```json
//! [
//!   { "item": "minecraft:stone", "aspects": { "rock": 1 } },
//!   { "item": ["minecraft:fern", "minecraft:dead_bush"], "aspects": { "plant": 1 } },
//!   { "tag": "minecraft:planks", "aspects": { "wood": 1 } },
//!   { "item": "minecraft:potion",
//!     "components": { "minecraft:potion_contents": { "potion": "minecraft:water" } },
//!     "aspects": { "water": 1 } },
//!   { "item": "minecraft:melon", "complex": true,
//!     "aspects": { "crop": 4 }, "remove": { "life": 5 } },
//!   { "item": "thaumrust_3:thaumonomicon", "from": "minecraft:bookshelf",
//!     "aspects": { "magic": 4 }, "merge": { "knowledge": 8 } }
//! ]
//! ```
//!
//! - `item` or `tag`, exactly one: an id, or a list of ids that get the same
//!   entry each. No `#` before a tag.
//! - `components`: only stacks whose components contain these values. Fields
//!   the entry leaves out do not matter.
//! - `from`: start from the aspects of this item, `new ObjectTags(id, meta)`.
//! - `remove`, `aspects` and `merge`: `ObjectTags#remove`, `#add` and `#merge`,
//!   done in this order. Aspects by [`Aspect::key`], amounts from 1 up.
//! - `complex`: true for `registerComplexObjectTag`. What the item's recipes
//!   give is added.
//!
//! An item's own entry (the original's exact damage) wins over a tag's (any
//! damage), and one with components over one without. Of entries for the same
//! thing a plain one wins over a complex one, the last plain one over those
//! before it, and the first complex one over those after it. So the order of
//! the files matters only when two of them have the same kind for one thing.

use std::collections::{BTreeMap, HashMap};
use std::num::NonZeroU16;

use serde::Deserialize;
use serde_json::Value;

use super::aspect::Aspect;
use super::list::AspectList;

/// The most aspects an entry keeps.
pub const MAX_ASPECTS: usize = 5;

/// `ThaumcraftApiHelper#cullTags`: while there are more than five aspects the
/// smallest goes, of equal ones the lowest id. Amounts of 0 go first of all.
pub fn cull(mut list: AspectList) -> AspectList {
    let zeros: Vec<_> = list.iter().filter(|&(_, n)| n == 0).collect();
    for (aspect, amount) in zeros {
        list.reduce(aspect, amount);
    }
    while list.len() > MAX_ASPECTS {
        let Some((aspect, amount)) = list.iter().min_by_key(|&(_, n)| n) else {
            break;
        };
        list.reduce(aspect, amount);
    }
    list
}

/// The item a look-up is about.
#[derive(Debug, Clone, Copy)]
pub struct Item<'a> {
    pub id: &'a str,
    /// Its components by id, as a JSON object; null for none.
    pub components: &'a Value,
}

impl<'a> Item<'a> {
    /// An item without components.
    pub fn plain(id: &'a str) -> Self {
        Self {
            id,
            components: &Value::Null,
        }
    }
}

/// What the table has to ask the game.
pub trait Facts {
    fn in_tag(&self, item: &str, tag: &str) -> bool;

    /// The aspects worked out from the item's recipes alone, without its own
    /// entry (`generateTagsFromRecipes`). It may look ingredients up in the
    /// table, and has to stop at an item it is already working on.
    fn derived(&self, _item: Item<'_>) -> Option<AspectList> {
        None
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum Ids {
    One(String),
    Many(Vec<String>),
}

type Amounts = BTreeMap<String, NonZeroU16>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    item: Option<Ids>,
    tag: Option<Ids>,
    #[serde(default)]
    components: BTreeMap<String, Value>,
    from: Option<String>,
    #[serde(default)]
    remove: Amounts,
    #[serde(default)]
    aspects: Amounts,
    #[serde(default)]
    merge: Amounts,
    #[serde(default)]
    complex: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Entry {
    components: BTreeMap<String, Value>,
    from: Option<String>,
    remove: Vec<(Aspect, i32)>,
    add: Vec<(Aspect, i32)>,
    merge: Vec<(Aspect, i32)>,
    complex: bool,
}

fn amounts(from: Amounts) -> Result<Vec<(Aspect, i32)>, String> {
    from.into_iter()
        .map(|(key, amount)| {
            let aspect = Aspect::from_key(&key).ok_or_else(|| format!("no aspect \"{key}\""))?;
            Ok((aspect, i32::from(amount.get())))
        })
        .collect()
}

/// Whether `value` has everything in `wanted`. NBT has no booleans, so true is
/// also 1.
fn contains(value: &Value, wanted: &Value) -> bool {
    fn number(v: &Value) -> Option<f64> {
        v.as_f64()
            .or_else(|| v.as_bool().map(|b| f64::from(u8::from(b))))
    }
    match (value, wanted) {
        (Value::Object(have), Value::Object(want)) => want
            .iter()
            .all(|(k, w)| have.get(k).is_some_and(|v| contains(v, w))),
        (Value::Array(have), Value::Array(want)) => {
            have.len() == want.len() && have.iter().zip(want).all(|(v, w)| contains(v, w))
        }
        _ => value == wanted || number(value).is_some_and(|n| number(wanted) == Some(n)),
    }
}

impl Entry {
    fn matches(&self, item: Item<'_>) -> bool {
        self.components.iter().all(|(id, wanted)| {
            item.components
                .get(id)
                .is_some_and(|value| contains(value, wanted))
        })
    }
}

/// The best match: the most components, then the last one.
fn best<'t>(entries: impl Iterator<Item = &'t Entry>, item: Item<'_>) -> Option<&'t Entry> {
    entries
        .filter(|e| e.matches(item))
        .max_by_key(|e| e.components.len())
}

/// Puts an entry in, by the original's rules for one that is there already.
fn put(entries: &mut Vec<Entry>, new: Entry) {
    match entries.iter_mut().find(|e| e.components == new.components) {
        // `registerComplexObjectTag` merges the old amounts into themselves.
        Some(_) if new.complex => {}
        Some(old) => *old = new,
        None => entries.push(new),
    }
}

/// All entries.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AspectTable {
    items: HashMap<String, Vec<Entry>>,
    /// In the order the tags first came in.
    tags: Vec<(String, Vec<Entry>)>,
}

impl AspectTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the entries of one file. With an error in it none are added.
    pub fn load(&mut self, json: &[u8]) -> Result<(), String> {
        let rows: Vec<Row> = serde_json::from_slice(json).map_err(|e| e.to_string())?;
        let mut parsed = Vec::with_capacity(rows.len());
        for (index, row) in rows.into_iter().enumerate() {
            let fail = |why: String| format!("entry {}: {why}", index + 1);
            let (ids, is_tag) = match (row.item, row.tag) {
                (Some(ids), None) => (ids, false),
                (None, Some(ids)) => (ids, true),
                _ => return Err(fail("needs either an item or a tag".into())),
            };
            let ids = match ids {
                Ids::One(id) => vec![id],
                Ids::Many(ids) => ids,
            };
            let not_full = |id: &&String| !id.contains(':') || id.starts_with('#');
            if let Some(id) = ids.iter().chain(&row.from).find(not_full) {
                return Err(fail(format!("\"{id}\" is not a full id")));
            }
            let entry = Entry {
                components: row.components,
                from: row.from,
                remove: amounts(row.remove).map_err(fail)?,
                add: amounts(row.aspects).map_err(fail)?,
                merge: amounts(row.merge).map_err(fail)?,
                complex: row.complex,
            };
            parsed.push((ids, is_tag, entry));
        }
        for (ids, is_tag, entry) in parsed {
            for id in ids {
                let entries = if !is_tag {
                    self.items.entry(id).or_default()
                } else {
                    let known = self.tags.iter().position(|(tag, _)| *tag == id);
                    let at = known.unwrap_or_else(|| {
                        self.tags.push((id, Vec::new()));
                        self.tags.len() - 1
                    });
                    &mut self.tags[at].1
                };
                put(entries, entry.clone());
            }
        }
        Ok(())
    }

    fn entry(&self, item: Item<'_>, facts: &dyn Facts) -> Option<&Entry> {
        let own = self.items.get(item.id).into_iter().flatten();
        best(own, item).or_else(|| {
            let tagged = self
                .tags
                .iter()
                .filter(|(tag, _)| facts.in_tag(item.id, tag));
            best(tagged.flat_map(|(_, entries)| entries), item)
        })
    }

    /// `ThaumcraftApi#exists`: whether the item has an entry.
    pub fn exists(&self, item: Item<'_>, facts: &dyn Facts) -> bool {
        self.entry(item, facts).is_some()
    }

    /// The aspects of one of the item, at most [`MAX_ASPECTS`]: from its entry,
    /// or without one from its recipes. None if neither gives any.
    ///
    /// What the original adds at look-up for a potion's effects or a filled
    /// jar is not in it.
    pub fn aspects_of(&self, item: Item<'_>, facts: &dyn Facts) -> Option<AspectList> {
        self.look_up(item, facts, &mut Vec::new())
            .filter(|list| !list.is_empty())
    }

    fn look_up<'t>(
        &'t self,
        item: Item<'_>,
        facts: &dyn Facts,
        open: &mut Vec<&'t Entry>,
    ) -> Option<AspectList> {
        let Some(entry) = self.entry(item, facts) else {
            return facts.derived(item).map(cull);
        };
        // Entries that start from each other end here.
        if open.iter().any(|&e| std::ptr::eq(e, entry)) {
            return None;
        }
        open.push(entry);
        let mut list = entry
            .from
            .as_deref()
            .and_then(|id| self.look_up(Item::plain(id), facts, open))
            .unwrap_or_default();
        open.pop();
        for &(aspect, amount) in &entry.remove {
            list.remove(aspect, amount);
        }
        for &(aspect, amount) in &entry.add {
            list.add(aspect, amount);
        }
        for &(aspect, amount) in &entry.merge {
            list.merge(aspect, amount);
        }
        if entry.complex {
            for (aspect, amount) in facts.derived(item).iter().flat_map(AspectList::iter) {
                list.add(aspect, amount);
            }
        }
        Some(cull(list))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Aspect::*;
    use serde_json::json;

    /// `*_log` items are in `minecraft:logs`; the recipes of item `0` give `1`.
    struct Game(&'static str, AspectList);

    impl Facts for Game {
        fn in_tag(&self, item: &str, tag: &str) -> bool {
            tag == "minecraft:logs" && item.ends_with("_log")
        }

        fn derived(&self, item: Item<'_>) -> Option<AspectList> {
            (item.id == self.0).then(|| self.1.clone())
        }
    }

    fn list(entries: &[(Aspect, i32)]) -> AspectList {
        entries.iter().copied().collect()
    }

    fn no_recipes() -> Game {
        Game("", AspectList::new())
    }

    fn table(files: &[Value]) -> AspectTable {
        let mut table = AspectTable::new();
        for file in files {
            table.load(file.to_string().as_bytes()).unwrap();
        }
        table
    }

    fn of(table: &AspectTable, id: &str) -> AspectList {
        table
            .aspects_of(Item::plain(id), &no_recipes())
            .unwrap_or_default()
    }

    #[test]
    fn a_plain_entry_is_the_list_as_given() {
        let t = table(&[json!([
            { "item": ["a:x", "a:y"], "aspects": { "rock": 1, "earth": 2 } }
        ])]);
        let recipe = Game("a:x", list(&[(Fire, 9)]));
        for id in ["a:x", "a:y"] {
            let got = t.aspects_of(Item::plain(id), &recipe).unwrap();
            assert_eq!(got, list(&[(Rock, 1), (Earth, 2)]));
        }
        assert!(t.exists(Item::plain("a:x"), &recipe));
    }

    #[test]
    fn an_item_without_an_entry_has_what_its_recipes_give() {
        let t = AspectTable::new();
        let recipe = Game("a:x", list(&[(Fire, 9)]));
        assert!(!t.exists(Item::plain("a:x"), &recipe));
        let got = t.aspects_of(Item::plain("a:x"), &recipe);
        assert_eq!(got, Some(list(&[(Fire, 9)])));
        assert_eq!(t.aspects_of(Item::plain("a:y"), &recipe), None);
    }

    #[test]
    fn at_most_five_and_the_smallest_go() {
        let six = [
            (Rock, 6),
            (Fire, 2),
            (Metal, 3),
            (Wood, 4),
            (Magic, 5),
            (Tool, 1),
        ];
        assert_eq!(cull(list(&six)), list(&six[..5]));
        assert_eq!(cull(list(&six[..5])), list(&six[..5]));
        let mut seven = list(&six);
        seven.add(Life, 7);
        let kept = [(Rock, 6), (Metal, 3), (Wood, 4), (Magic, 5), (Life, 7)];
        assert_eq!(cull(seven), list(&kept));
    }

    #[test]
    fn of_equal_ones_the_lowest_id_goes() {
        let same = [Eldritch, Wind, Motion, Rock, Metal, Wood].map(|a| (a, 2));
        let culled = cull(list(&same));
        assert_eq!((culled.len(), culled.amount(Wind)), (5, 0));
    }

    #[test]
    fn zero_is_absent_and_negative_goes_before_positive() {
        assert_eq!(cull(list(&[(Rock, 1), (Fire, 0)])), list(&[(Rock, 1)]));
        let five = list(&[(Rock, 1), (Fire, 1), (Metal, 1), (Wood, 1), (Tool, 1)]);
        let mut six = five.clone();
        six.remove(Magic, 3);
        assert_eq!(cull(six), five);
    }

    #[test]
    fn a_complex_entry_adds_to_what_the_recipes_give() {
        let t = table(&[json!([
            { "item": "a:x", "complex": true, "aspects": { "rock": 2 }, "remove": { "earth": 2 } }
        ])]);
        // Until something works recipes out there are only the listed ones.
        assert_eq!(of(&t, "a:x").amount(Rock), 2);
        for (earth, left) in [(8, 6), (2, 0), (1, -1)] {
            let recipe = Game("a:x", list(&[(Earth, earth), (Rock, 1)]));
            let got = t.aspects_of(Item::plain("a:x"), &recipe).unwrap();
            assert_eq!((got.amount(Rock), got.amount(Earth)), (3, left));
            assert_eq!(got.len(), if left == 0 { 1 } else { 2 });
        }
    }

    #[test]
    fn a_complex_entry_is_culled_after_the_recipes_are_added() {
        let t = table(&[json!([
            { "item": "a:x", "complex": true, "aspects": { "mechanism": 2, "sound": 4 } }
        ])]);
        let made = [
            (Mechanism, 1),
            (Wood, 8),
            (Crystal, 8),
            (Valuable, 6),
            (Magic, 4),
        ];
        let got = t.aspects_of(Item::plain("a:x"), &Game("a:x", list(&made)));
        let mut expected = list(&made[1..]);
        expected.add(Sound, 4);
        assert_eq!(got, Some(expected));
    }

    #[test]
    fn a_complex_entry_changes_nothing_where_one_exists() {
        let plain = json!([{ "item": "a:x", "aspects": { "rock": 1 } }]);
        let complex = json!([
            { "item": "a:x", "complex": true, "aspects": { "rock": 5, "fire": 3 } }
        ]);
        let recipe = Game("a:x", list(&[(Life, 1)]));
        for files in [[plain.clone(), complex.clone()], [complex, plain]] {
            let got = table(&files).aspects_of(Item::plain("a:x"), &recipe);
            assert_eq!(got, Some(list(&[(Rock, 1)])));
        }
    }

    #[test]
    fn the_last_plain_entry_replaces() {
        let t = table(&[json!([
            { "item": "a:x", "aspects": { "rock": 1 } },
            { "item": "a:x", "aspects": { "fire": 2 } }
        ])]);
        assert_eq!(of(&t, "a:x"), list(&[(Fire, 2)]));
    }

    #[test]
    fn an_items_own_entry_wins_over_its_tag() {
        let t = table(&[json!([
            { "item": "a:silver_log", "aspects": { "magic": 1 } },
            { "tag": "minecraft:logs", "aspects": { "wood": 4 } }
        ])]);
        assert_eq!(of(&t, "a:silver_log"), list(&[(Magic, 1)]));
        assert_eq!(of(&t, "a:oak_log"), list(&[(Wood, 4)]));
        assert!(!t.exists(Item::plain("a:stone"), &no_recipes()));
    }

    #[test]
    fn components_have_to_be_there_and_win_over_none() {
        let t = table(&[json!([
            { "item": "a:phial",
              "components": { "a:essentia": { "aspect": "wind", "full": true } },
              "aspects": { "wind": 8 } },
            { "item": "a:phial", "aspects": { "crystal": 1 } }
        ])]);
        let aspects = |components: Value| {
            let item = Item {
                id: "a:phial",
                components: &components,
            };
            t.aspects_of(item, &no_recipes()).unwrap()
        };
        let wind = json!({ "a:essentia": { "aspect": "wind", "full": 1, "amount": 8 }, "b:c": 1 });
        assert_eq!(aspects(wind), list(&[(Wind, 8)]));
        let flux = json!({ "a:essentia": { "aspect": "flux", "full": 1 } });
        assert_eq!(aspects(flux), list(&[(Crystal, 1)]));
        assert_eq!(aspects(Value::Null), list(&[(Crystal, 1)]));
    }

    #[test]
    fn starts_from_another_entry_and_merges_the_larger() {
        let t = table(&[json!([
            { "item": "a:book", "from": "a:shelf",
              "aspects": { "magic": 4 }, "merge": { "knowledge": 8 } },
            { "item": "a:shelf", "aspects": { "knowledge": 6, "wood": 6 } }
        ])]);
        let book = list(&[(Knowledge, 8), (Wood, 6), (Magic, 4)]);
        assert_eq!(of(&t, "a:book"), book);
        assert_eq!(of(&t, "a:shelf"), list(&[(Knowledge, 6), (Wood, 6)]));
    }

    #[test]
    fn the_start_has_its_own_recipes_and_can_be_the_same_item() {
        let t = table(&[json!([
            { "item": "a:full", "complex": true, "from": "a:bucket", "aspects": { "water": 4 } },
            { "item": "a:bucket", "complex": true, "aspects": { "void": 1 } },
            { "item": "a:bucket", "components": { "a:c": 1 },
              "from": "a:bucket", "remove": { "void": 1 } }
        ])]);
        let recipe = Game("a:bucket", list(&[(Metal, 12)]));
        let got = t.aspects_of(Item::plain("a:full"), &recipe);
        assert_eq!(got, Some(list(&[(Metal, 12), (Void, 1), (Water, 4)])));
        let item = Item {
            id: "a:bucket",
            components: &json!({ "a:c": 1 }),
        };
        let got = t.aspects_of(item, &recipe);
        assert_eq!(got, Some(list(&[(Metal, 12)])));
    }

    #[test]
    fn entries_that_start_from_each_other_end() {
        let t = table(&[json!([
            { "item": "a:x", "from": "a:y", "aspects": { "rock": 1 } },
            { "item": "a:y", "from": "a:x", "aspects": { "fire": 1 } }
        ])]);
        assert_eq!(of(&t, "a:x"), list(&[(Rock, 1), (Fire, 1)]));
    }

    #[test]
    fn a_file_with_an_error_adds_nothing() {
        for bad in [
            json!({ "item": "a:y", "aspects": { "aura": 1 } }),
            json!({ "item": "a:y", "aspects": { "rock": 0 } }),
            json!({ "item": "a:y", "aspects": { "rock": -1 } }),
            json!({ "item": "a:y", "tag": "a:z", "aspects": {} }),
            json!({ "aspects": { "rock": 1 } }),
            json!({ "item": "y", "aspects": { "rock": 1 } }),
            json!({ "item": "a:y", "from": "z" }),
            json!({ "tag": "#a:y", "aspects": { "rock": 1 } }),
            json!({ "item": "a:y", "aspect": { "rock": 1 } }),
        ] {
            let mut t = AspectTable::new();
            let file = json!([{ "item": "a:x", "aspects": { "rock": 1 } }, bad]);
            assert!(t.load(file.to_string().as_bytes()).is_err(), "{file}");
            assert_eq!(t, AspectTable::new());
        }
    }

    /// Every file of the mod, also one no other test names.
    #[test]
    fn every_file_of_the_mod_loads() {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/content/data/thaumrust_3/item_aspects"
        );
        let mut table = AspectTable::new();
        let mut files = 0;
        for file in std::fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_some_and(|e| e == "json") {
                let json = std::fs::read(&path).unwrap();
                assert_eq!(table.load(&json), Ok(()), "{}", path.display());
                files += 1;
            }
        }
        assert!(files >= 3, "only {files} files");
        assert!(!table.items.is_empty());
    }
}
