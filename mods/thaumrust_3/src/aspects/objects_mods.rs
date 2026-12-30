//! Object aspects of the ore dictionary's names and of other mods' items
//! (`Config#initModCompatibility`).
//!
//! An ore dictionary name is its `c:` item tag. The few names that have no such
//! tag are the items the ported mods had under them, by id. An item's own entry
//! wins over its tags, so nothing here changes the vanilla and own objects of
//! `data/thaumrust_3/item_aspects`.
//!
//! An ore of 1.4.7 dropped itself, today's drops raw metal: that has the aspects
//! of its ore. Raw lead has none, as lead ore has no entry in the original.

use super::table::AspectTable;

/// The entries, in the format of [`super::table`].
pub const ENTRIES: &str = r#"[
  { "tag": "c:dusts/iron", "aspects": { "metal": 7, "destruction": 1 } },
  { "tag": "c:dusts/gold", "aspects": { "metal": 7, "valuable": 4, "destruction": 1 } },

  { "tag": ["c:ores/copper", "c:raw_materials/copper"], "aspects": { "metal": 5, "exchange": 1, "rock": 2 } },
  { "tag": "c:ingots/copper", "aspects": { "metal": 6, "life": 2 } },
  { "tag": "c:dusts/copper", "aspects": { "metal": 5, "life": 2, "destruction": 1 } },

  { "tag": ["c:ores/tin", "c:raw_materials/tin"], "aspects": { "metal": 5, "control": 1, "rock": 2 } },
  { "tag": "c:ingots/tin", "aspects": { "metal": 6, "crystal": 2 } },
  { "tag": "c:dusts/tin", "aspects": { "metal": 5, "crystal": 2, "destruction": 1 } },

  { "tag": ["c:ores/silver", "c:raw_materials/silver"], "aspects": { "metal": 5, "exchange": 1, "rock": 2 } },
  { "tag": "c:ingots/silver", "aspects": { "metal": 6, "exchange": 2 } },
  { "tag": "c:dusts/silver", "aspects": { "metal": 5, "exchange": 2, "destruction": 1 } },

  { "tag": "c:ingots/lead", "aspects": { "metal": 6, "void": 2 } },
  { "tag": "c:dusts/lead", "aspects": { "metal": 5, "void": 2, "destruction": 1 } },

  { "tag": ["c:ores/uranium", "c:raw_materials/uranium", "c:ingots/uranium"], "aspects": { "metal": 6, "poison": 4, "power": 6 } },
  { "item": "inrustrialcraft_2:uranium_drop", "aspects": { "metal": 6, "poison": 4, "power": 6 } },

  { "tag": ["c:ingots/brass", "c:ingots/bronze"], "aspects": { "metal": 6, "control": 1, "exchange": 1 } },
  { "tag": ["c:dusts/brass", "c:dusts/bronze"], "aspects": { "metal": 5, "control": 1, "exchange": 1, "destruction": 1 } },
  { "tag": "c:ingots/refined_iron", "aspects": { "metal": 7, "pure": 1 } },
  { "tag": "c:ingots/steel", "aspects": { "metal": 7, "craft": 1 } },

  { "tag": ["c:gems/ruby", "c:gems/green_sapphire", "c:gems/sapphire"], "aspects": { "crystal": 8, "valuable": 4 } },
  { "tag": "c:gems/certus_quartz", "aspects": { "crystal": 4, "power": 1 } },
  { "tag": "c:dusts/nikolite", "aspects": { "power": 2, "mechanism": 2 } },
  { "tag": "c:dusts/sulfur", "aspects": { "life": 2, "fire": 1 } },

  { "tag": "minecraft:logs", "aspects": { "wood": 8 } },
  { "item": ["inrustrialcraft_2:rubber_wood", "rustpower_2:rubber_log"], "aspects": { "wood": 6, "motion": 1, "tool": 1 } },
  { "item": "inrustrialcraft_2:rubber", "aspects": { "motion": 2, "control": 2 } },

  { "item": "rustpower_2:flax_seeds", "aspects": { "plant": 1, "exchange": 1 } }
]"#;

/// Adds the entries to a table. Before the data packs' files, so that those can
/// replace them.
pub fn add_to(table: &mut AspectTable) -> Result<(), String> {
    table.load(ENTRIES.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect::{self, *};
    use crate::aspects::list::AspectList;
    use crate::aspects::table::{Facts, Item, MAX_ASPECTS};
    use serde_json::Value;
    use std::collections::HashSet;

    /// The tables of vanilla and own objects.
    const OTHERS: [&str; 3] = [
        include_str!("../../content/data/thaumrust_3/item_aspects/vanilla_plain.json"),
        include_str!("../../content/data/thaumrust_3/item_aspects/vanilla_complex.json"),
        include_str!("../../content/data/thaumrust_3/item_aspects/own.json"),
    ];

    /// Every item is in this one tag.
    struct In(&'static str);

    impl Facts for In {
        fn in_tag(&self, _item: &str, tag: &str) -> bool {
            tag == self.0
        }
    }

    /// Only this one item is in the tag.
    struct Only<'a>(&'a str, &'static str);

    impl Facts for Only<'_> {
        fn in_tag(&self, item: &str, tag: &str) -> bool {
            item == self.0 && tag == self.1
        }
    }

    /// All ids of a file: `item x` or `tag x`.
    fn ids(json: &str) -> Vec<String> {
        let rows: Vec<Value> = serde_json::from_str(json).unwrap();
        let mut found = Vec::new();
        for row in &rows {
            for kind in ["item", "tag"] {
                match &row[kind] {
                    Value::String(id) => found.push(format!("{kind} {id}")),
                    Value::Array(many) => found.extend(
                        many.iter()
                            .map(|id| format!("{kind} {}", id.as_str().unwrap())),
                    ),
                    _ => {}
                }
            }
        }
        found
    }

    fn mods() -> AspectTable {
        let mut table = AspectTable::new();
        add_to(&mut table).unwrap();
        table
    }

    fn list(entries: &[(Aspect, i32)]) -> Option<AspectList> {
        Some(entries.iter().copied().collect())
    }

    fn tagged(tag: &'static str) -> Option<AspectList> {
        mods().aspects_of(Item::plain("a:b"), &In(tag))
    }

    fn item(id: &str) -> Option<AspectList> {
        // Logs too: the item's own entry has to win.
        mods().aspects_of(Item::plain(id), &In("minecraft:logs"))
    }

    #[test]
    fn no_id_repeats_the_other_tables() {
        let others: HashSet<String> = OTHERS.iter().flat_map(|json| ids(json)).collect();
        assert!(others.contains("item minecraft:stone"));
        let mut seen = HashSet::new();
        for id in ids(ENTRIES) {
            assert!(!others.contains(&id), "{id} is in another table");
            assert!(seen.insert(id.clone()), "{id} is here twice");
        }
        assert_eq!(seen.len(), 37);
    }

    #[test]
    fn every_entry_gives_aspects_and_none_is_culled() {
        let rows: Vec<Value> = serde_json::from_str(ENTRIES).unwrap();
        for row in rows {
            let kinds = row["aspects"].as_object().unwrap().len();
            assert!((1..=MAX_ASPECTS).contains(&kinds), "{row}");
        }
    }

    #[test]
    fn metals() {
        assert_eq!(
            tagged("c:dusts/iron"),
            list(&[(Metal, 7), (Destruction, 1)])
        );
        assert_eq!(
            tagged("c:dusts/gold"),
            list(&[(Metal, 7), (Valuable, 4), (Destruction, 1)])
        );
        // The ore's own aspect, then what ingot and dust have two of.
        for (ore, of_ore, ingot, dust, own) in [
            (
                "c:ores/copper",
                Exchange,
                "c:ingots/copper",
                "c:dusts/copper",
                Life,
            ),
            (
                "c:ores/tin",
                Control,
                "c:ingots/tin",
                "c:dusts/tin",
                Crystal,
            ),
            (
                "c:ores/silver",
                Exchange,
                "c:ingots/silver",
                "c:dusts/silver",
                Exchange,
            ),
        ] {
            assert_eq!(tagged(ore), list(&[(Metal, 5), (of_ore, 1), (Rock, 2)]));
            assert_eq!(tagged(ingot), list(&[(Metal, 6), (own, 2)]));
            assert_eq!(
                tagged(dust),
                list(&[(Metal, 5), (own, 2), (Destruction, 1)])
            );
        }
        assert_eq!(tagged("c:ingots/lead"), list(&[(Metal, 6), (Void, 2)]));
        assert_eq!(
            tagged("c:dusts/lead"),
            list(&[(Metal, 5), (Void, 2), (Destruction, 1)])
        );
        // The original has no entry for it.
        assert_eq!(tagged("c:ores/lead"), None);
    }

    #[test]
    fn raw_metal_has_the_aspects_of_its_ore() {
        let mut table = mods();
        for json in OTHERS {
            table.load(json.as_bytes()).unwrap();
        }
        let of = |id: &str, tag| table.aspects_of(Item::plain(id), &Only(id, tag));
        for (metal, aspects) in [
            ("iron", list(&[(Metal, 6), (Rock, 2)])),
            ("gold", list(&[(Metal, 6), (Rock, 2), (Valuable, 4)])),
        ] {
            assert_eq!(of(&format!("minecraft:{metal}_ore"), "c:ores"), aspects);
            let raw = of(&format!("minecraft:raw_{metal}"), "c:raw_materials");
            assert_eq!(raw, aspects);
        }
        let copper = of("minecraft:raw_copper", "c:raw_materials/copper");
        assert_eq!(copper, list(&[(Metal, 5), (Exchange, 1), (Rock, 2)]));
        assert_eq!(copper, of("minecraft:copper_ore", "c:ores/copper"));
        for (raw, ore) in [
            ("c:raw_materials/tin", "c:ores/tin"),
            ("c:raw_materials/silver", "c:ores/silver"),
            ("c:raw_materials/uranium", "c:ores/uranium"),
        ] {
            assert!(tagged(raw).is_some(), "{raw}");
            assert_eq!(tagged(raw), tagged(ore), "{raw}");
        }
        assert_eq!(tagged("c:raw_materials/lead"), None);
    }

    /// Its recipe is nine raw metals, and would give it aspects.
    #[test]
    fn a_block_of_raw_metal_has_none() {
        struct Nine;
        impl Facts for Nine {
            fn in_tag(&self, _item: &str, _tag: &str) -> bool {
                false
            }
            fn derived(&self, _item: Item<'_>) -> Option<AspectList> {
                list(&[(Metal, 40)])
            }
        }
        let mut table = mods();
        table.load(OTHERS[0].as_bytes()).unwrap();
        for metal in ["iron", "gold", "copper"] {
            let id = format!("minecraft:raw_{metal}_block");
            assert_eq!(table.aspects_of(Item::plain(&id), &Nine), None, "{id}");
        }
    }

    #[test]
    fn alloys_and_uranium() {
        for tag in ["c:ingots/brass", "c:ingots/bronze"] {
            assert_eq!(
                tagged(tag),
                list(&[(Metal, 6), (Control, 1), (Exchange, 1)])
            );
        }
        for tag in ["c:dusts/brass", "c:dusts/bronze"] {
            assert_eq!(
                tagged(tag),
                list(&[(Metal, 5), (Control, 1), (Exchange, 1), (Destruction, 1)])
            );
        }
        assert_eq!(
            tagged("c:ingots/refined_iron"),
            list(&[(Metal, 7), (Pure, 1)])
        );
        assert_eq!(tagged("c:ingots/steel"), list(&[(Metal, 7), (Craft, 1)]));
        let uranium = list(&[(Metal, 6), (Poison, 4), (Power, 6)]);
        assert_eq!(tagged("c:ores/uranium"), uranium);
        assert_eq!(tagged("c:ingots/uranium"), uranium);
        assert_eq!(item("inrustrialcraft_2:uranium_drop"), uranium);
    }

    #[test]
    fn gems_and_minerals() {
        for tag in ["c:gems/ruby", "c:gems/green_sapphire", "c:gems/sapphire"] {
            assert_eq!(tagged(tag), list(&[(Crystal, 8), (Valuable, 4)]));
        }
        assert_eq!(
            tagged("c:gems/certus_quartz"),
            list(&[(Crystal, 4), (Power, 1)])
        );
        assert_eq!(
            tagged("c:dusts/nikolite"),
            list(&[(Power, 2), (Mechanism, 2)])
        );
        assert_eq!(tagged("c:dusts/sulfur"), list(&[(Life, 2), (Fire, 1)]));
    }

    #[test]
    fn wood_rubber_and_flax() {
        assert_eq!(tagged("minecraft:logs"), list(&[(Wood, 8)]));
        for id in ["inrustrialcraft_2:rubber_wood", "rustpower_2:rubber_log"] {
            assert_eq!(item(id), list(&[(Wood, 6), (Motion, 1), (Tool, 1)]));
        }
        assert_eq!(
            item("inrustrialcraft_2:rubber"),
            list(&[(Motion, 2), (Control, 2)])
        );
        assert_eq!(
            item("rustpower_2:flax_seeds"),
            list(&[(Plant, 1), (Exchange, 1)])
        );
    }

    #[test]
    fn a_tag_changes_no_item_of_the_other_tables() {
        let mut alone = AspectTable::new();
        let mut both = mods();
        for json in OTHERS {
            alone.load(json.as_bytes()).unwrap();
            both.load(json.as_bytes()).unwrap();
        }
        for tag in ["minecraft:logs", "c:ingots/copper"] {
            for json in OTHERS {
                for id in ids(json) {
                    let Some(id) = id.strip_prefix("item ") else {
                        continue;
                    };
                    let item = Item::plain(id);
                    let facts = Only(id, tag);
                    // One only for a potion or the like is no entry of the plain item.
                    if alone.exists(item, &facts) {
                        assert_eq!(
                            both.aspects_of(item, &facts),
                            alone.aspects_of(item, &facts),
                            "{id}"
                        );
                    }
                }
            }
        }
    }
}
