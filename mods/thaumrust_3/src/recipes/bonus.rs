//! Smelting bonus rules: what the infernal furnace adds to a smelted result, and what the metals of other
//! mods bring with them (`Config#initModCompatibility`).
//!
//! The bonuses are data, `data/thaumrust_3/smelting_bonus/*.json`, each file a list of rows:
//! ```json
//! [
//!   { "item": "minecraft:iron_ingot", "bonus": "minecraft:iron_nugget" },
//!   { "tag": "c:ingots/tin", "bonus": "#thaumrust_3:tin_nuggets" }
//! ]
//! ```
//! `item` or `tag` is the smelted result. A bonus with a `#` is the first item of that tag. A result's own
//! row wins over a tag's, and a later row over an earlier one.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;
use crate::research::entry::Metal;

/// Inputs in this item tag give no bonus.
pub const NO_BONUS: &str = "thaumrust_3:no_smelting_bonus";

pub const METALS: [Metal; 4] = [Metal::Copper, Metal::Tin, Metal::Silver, Metal::Lead];

/// The tag of a metal's ingots.
pub fn ingots(metal: Metal) -> &'static str {
    match metal {
        Metal::Copper => "c:ingots/copper",
        Metal::Tin => "c:ingots/tin",
        Metal::Silver => "c:ingots/silver",
        Metal::Lead => "c:ingots/lead",
    }
}

pub fn cluster(metal: Metal) -> &'static str {
    match metal {
        Metal::Copper => "thaumrust_3:native_copper_cluster",
        Metal::Tin => "thaumrust_3:native_tin_cluster",
        Metal::Silver => "thaumrust_3:native_silver_cluster",
        Metal::Lead => "thaumrust_3:native_lead_cluster",
    }
}

/// Our own nugget of a metal; copper's is vanilla.
pub fn nugget(metal: Metal) -> Option<&'static str> {
    match metal {
        Metal::Copper => None,
        Metal::Tin => Some("thaumrust_3:tin_nugget"),
        Metal::Silver => Some("thaumrust_3:silver_nugget"),
        Metal::Lead => Some("thaumrust_3:lead_nugget"),
    }
}

/// The item a tag stands for: the first of another mod or the game, else the first of ours. The order of a
/// tag's items is that of the packs, which must not decide whose nugget is made.
pub fn others_first<T: Copy>(items: &[T], id: impl Fn(T) -> String) -> Option<T> {
    let others = |item: &&T| !id(**item).starts_with("thaumrust_3:");
    items.iter().find(others).or(items.first()).copied()
}

/// Whether the game has the metal. Copper is vanilla; the others need an item in their ingot tag, which
/// `has_items` answers.
pub fn is_found(metal: Metal, has_items: impl Fn(&str) -> bool) -> bool {
    metal == Metal::Copper || has_items(ingots(metal))
}

/// The clusters and nuggets the creative tab leaves out.
pub fn hidden_items(found: impl Fn(Metal) -> bool) -> Vec<&'static str> {
    let missing = METALS.into_iter().filter(|metal| !found(*metal));
    missing
        .flat_map(|metal| [Some(cluster(metal)), nugget(metal)])
        .flatten()
        .collect()
}

/// The aspects of a found metal's cluster. Without the metal it has only what the table says.
pub fn cluster_aspects(item: &str, found: impl Fn(Metal) -> bool) -> Option<AspectList> {
    let metal = METALS.into_iter().find(|metal| cluster(*metal) == item)?;
    let own = match metal {
        Metal::Copper => Aspect::Life,
        Metal::Tin => Aspect::Crystal,
        Metal::Silver => Aspect::Exchange,
        Metal::Lead => Aspect::Void,
    };
    let list = [(Aspect::Metal, 12), (Aspect::Rock, 2), (own, 4)];
    found(metal).then(|| list.into_iter().collect())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    item: Option<String>,
    tag: Option<String>,
    bonus: String,
}

/// The loaded bonuses.
#[derive(Debug, Clone, Default)]
pub struct Bonuses(Vec<Row>);

impl Bonuses {
    /// Adds a file's rows; one with an error adds none.
    pub fn load(&mut self, json: &[u8]) -> Result<(), String> {
        let rows: Vec<Row> = serde_json::from_slice(json).map_err(|why| why.to_string())?;
        if rows
            .iter()
            .any(|row| row.item.is_some() == row.tag.is_some())
        {
            return Err("a row needs either an item or a tag".into());
        }
        self.0.extend(rows);
        Ok(())
    }

    /// The bonus for a smelted result: an item, or a tag with its `#`.
    pub fn of(&self, result: &str, in_tag: impl Fn(&str, &str) -> bool) -> Option<&str> {
        let rows = || self.0.iter().rev();
        let tagged = |row: &&Row| row.tag.as_deref().is_some_and(|tag| in_tag(result, tag));
        rows()
            .find(|row| row.item.as_deref() == Some(result))
            .or_else(|| rows().find(tagged))
            .map(|row| &*row.bonus)
    }

    /// The bonus for a result smelted from `input`: none for a dust.
    pub fn after(
        &self,
        input: &str,
        result: &str,
        in_tag: impl Fn(&str, &str) -> bool,
    ) -> Option<&str> {
        if in_tag(input, NO_BONUS) {
            return None;
        }
        self.of(result, in_tag)
    }
}

/// How many the bonus is: one time in four one, or with bellows a coin flip for each.
/// `below` gives a random number under its argument.
pub fn roll(bellows: u32, mut below: impl FnMut(i32) -> i32) -> u32 {
    if bellows == 0 {
        u32::from(below(4) == 0)
    } else {
        (0..bellows).map(|_| u32::from(below(2) == 1)).sum()
    }
}

/// The items of `tag` in the order its files name them, tags in it included. `read` gives a tag's file.
pub fn tag_items<'a>(tag: &str, read: &impl Fn(&str) -> Option<&'a [u8]>) -> Vec<String> {
    fn add<'a>(
        tag: &str,
        read: &impl Fn(&str) -> Option<&'a [u8]>,
        seen: &mut Vec<String>,
        items: &mut Vec<String>,
    ) {
        if seen.iter().any(|old| old == tag) {
            return;
        }
        seen.push(tag.to_owned());
        let file: Option<Value> = read(tag).and_then(|json| serde_json::from_slice(json).ok());
        let values = file.as_ref().and_then(|file| file["values"].as_array());
        for value in values.into_iter().flatten() {
            let Some(id) = value.as_str().or_else(|| value["id"].as_str()) else {
                continue;
            };
            match id.strip_prefix('#') {
                Some(inner) => add(inner, read, seen, items),
                None if items.iter().any(|old| old == id) => {}
                None => items.push(id.to_owned()),
            }
        }
    }
    let mut items = Vec::new();
    add(tag, read, &mut Vec::new(), &mut items);
    items
}

fn exists(item: &str) -> Value {
    json!({ "type": "neoforge:item_exists", "item": item })
}

fn missing(item: &str) -> Value {
    json!({ "type": "neoforge:not", "value": exists(item) })
}

/// The conditions that hold for the first of the ingots that exists, and for no other.
fn is_first(ingots: &[String], index: usize) -> Vec<Value> {
    let earlier = ingots[..index].iter().map(|item| missing(item));
    earlier.chain([exists(&ingots[index])]).collect()
}

/// The mods here with nuggets of these metals, by the name `<mod>:<metal>_nugget`.
const NUGGET_MODS: [&str; 2] = ["rustpower_2", "thermal_expansion"];

/// The crafting recipes of our nugget of a metal, by id (`Config:2904`, `Config:2909`): nine make the first
/// ingot that exists, and each ingot makes nine where no other mod has the nugget (and so its own recipe).
pub fn nugget_recipes(metal: Metal, ingots: &[String]) -> Vec<(String, Value)> {
    let Some(nugget) = nugget(metal) else {
        return Vec::new();
    };
    let name = nugget.trim_start_matches("thaumrust_3:");
    let mut mods = NUGGET_MODS.to_vec();
    for (owner, _) in ingots.iter().filter_map(|ingot| ingot.split_once(':')) {
        if owner != "thaumrust_3" && !mods.contains(&owner) {
            mods.push(owner);
        }
    }
    let mut recipes = Vec::new();
    for (index, ingot) in ingots.iter().enumerate() {
        let nine = json!({
            "neoforge:conditions": is_first(ingots, index),
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": { "#": nugget },
            "pattern": ["###", "###", "###"],
            "result": { "count": 1, "id": ingot },
        });
        let others = mods.iter().map(|owner| missing(&format!("{owner}:{name}")));
        let conditions: Vec<Value> = [exists(ingot)].into_iter().chain(others).collect();
        let one = json!({
            "neoforge:conditions": conditions,
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [ingot],
            "result": { "count": 9, "id": nugget },
        });
        let id = |what: &str| format!("thaumrust_3:crafting/metals/{name}{what}_{index}");
        recipes.push((id("s_to_ingot"), nine));
        recipes.push((id("s_from_ingot"), one));
    }
    recipes
}

/// The smelting recipes of a metal's cluster, by id: one for each ingot, of which the game loads only that of
/// the first ingot that exists.
pub fn cluster_recipes(metal: Metal, ingots: &[String]) -> Vec<(String, Value)> {
    let recipe = |(index, ingot): (usize, &String)| {
        let name = cluster(metal).trim_start_matches("thaumrust_3:");
        let json = json!({
            "neoforge:conditions": is_first(ingots, index),
            "type": "minecraft:smelting",
            "category": "misc",
            "cookingtime": 200,
            // The original's 1.0 is for each of the two ingots; a recipe's here is for the whole smelt.
            "experience": 2.0,
            "ingredient": cluster(metal),
            "result": { "count": 2, "id": ingot },
        });
        let id = format!("thaumrust_3:smelting/metals/{name}_{index}");
        (id, json)
    };
    ingots.iter().enumerate().map(recipe).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = include_str!("../../content/data/thaumrust_3/smelting_bonus/bonuses.json");
    const EXCLUDED: &str =
        include_str!("../../content/data/thaumrust_3/tags/item/no_smelting_bonus.json");
    const COPPER: &str = include_str!(
        "../../content/data/thaumrust_3/recipe/smelting/metals/native_copper_cluster.json"
    );

    fn bonuses() -> Bonuses {
        let mut bonuses = Bonuses::default();
        bonuses.load(DATA.as_bytes()).unwrap();
        bonuses
    }

    fn no_tags(_: &str, _: &str) -> bool {
        false
    }

    /// `java.util.Random`'s `nextInt`, for the powers of two the roll asks for.
    fn random(seed: i64) -> impl FnMut(i32) -> i32 {
        let mut state = (seed ^ 0x5DEE_CE66D) & ((1 << 48) - 1);
        move |bound| {
            state = state.wrapping_mul(0x5DEE_CE66D).wrapping_add(11) & ((1 << 48) - 1);
            ((i64::from(bound) * (state >> 17)) >> 31) as i32
        }
    }

    #[test]
    fn six_results_and_copper_have_their_bonus_and_others_none() {
        let bonuses = bonuses();
        for (result, bonus) in [
            ("minecraft:gold_ingot", "minecraft:gold_nugget"),
            ("minecraft:iron_ingot", "minecraft:iron_nugget"),
            ("thaumrust_3:quicksilver", "thaumrust_3:quicksilver_drop"),
            ("minecraft:cooked_chicken", "thaumrust_3:chicken_nugget"),
            ("minecraft:cooked_beef", "thaumrust_3:beef_nugget"),
            ("minecraft:cooked_porkchop", "thaumrust_3:pork_nugget"),
            ("minecraft:copper_ingot", "minecraft:copper_nugget"),
        ] {
            assert_eq!(bonuses.of(result, no_tags), Some(bonus), "{result}");
        }
        for result in ["minecraft:glass", "minecraft:stone", "a:tin_ingot"] {
            assert_eq!(bonuses.of(result, no_tags), None, "{result}");
        }
    }

    #[test]
    fn every_ingot_of_a_metal_has_the_bonus_once_it_is_in_the_tag() {
        for (metal, bonus) in [
            (Metal::Tin, "#thaumrust_3:tin_nuggets"),
            (Metal::Silver, "#thaumrust_3:silver_nuggets"),
            (Metal::Lead, "#thaumrust_3:lead_nuggets"),
        ] {
            let filled = |_: &str, tag: &str| tag == ingots(metal);
            for ingot in ["a:ingot", "b:ingot"] {
                assert_eq!(bonuses().of(ingot, filled), Some(bonus));
                assert_eq!(bonuses().of(ingot, no_tags), None);
            }
        }
    }

    #[test]
    fn the_six_dusts_give_no_bonus() {
        let file: Value = serde_json::from_str(EXCLUDED).unwrap();
        let tags: Vec<&str> = file["values"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value["id"].as_str().unwrap())
            .collect();
        let dusts = ["iron", "gold", "copper", "tin", "silver", "lead"];
        assert_eq!(tags, dusts.map(|metal| format!("#c:dusts/{metal}")));

        let in_tag = |item: &str, tag: &str| item == "a:iron_dust" && tag == NO_BONUS;
        let bonuses = bonuses();
        let after = |input| bonuses.after(input, "minecraft:iron_ingot", in_tag);
        assert_eq!(after("a:iron_dust"), None);
        assert_eq!(after("minecraft:raw_iron"), Some("minecraft:iron_nugget"));
    }

    #[test]
    fn a_later_row_replaces_and_a_wrong_file_adds_nothing() {
        let mut bonuses = bonuses();
        let row = br#"[{ "item": "minecraft:iron_ingot", "bonus": "a:b" }]"#;
        bonuses.load(row).unwrap();
        assert_eq!(bonuses.of("minecraft:iron_ingot", no_tags), Some("a:b"));
        for wrong in [
            r#"[{ "item": "a:x", "bonus": "a:y" }, { "bonus": "a:y" }]"#,
            r#"[{ "item": "a:x", "tag": "a:x", "bonus": "a:y" }]"#,
        ] {
            assert!(bonuses.load(wrong.as_bytes()).is_err());
        }
        assert_eq!(bonuses.of("a:x", no_tags), None);
    }

    #[test]
    fn the_roll_is_one_in_four_or_a_coin_for_each_bellows() {
        for (bellows, most, average) in [(0, 1, 0.25), (1, 1, 0.5), (2, 2, 1.0), (3, 3, 1.5)] {
            let mut random = random(42);
            let rolls: Vec<u32> = (0..10_000).map(|_| roll(bellows, &mut random)).collect();
            assert_eq!(rolls.iter().max(), Some(&most));
            assert_eq!(rolls.iter().min(), Some(&0));
            let mean = f64::from(rolls.iter().sum::<u32>()) / 10_000.0;
            assert!((mean - average).abs() < 0.03, "{bellows}: {mean}");
        }
        assert_eq!(roll(0, |_| 0), 1);
        assert_eq!(roll(0, |_| 1), 0);
        assert_eq!(roll(3, |_| 1), 3);
    }

    #[test]
    fn copper_is_always_there_and_the_others_with_an_ingot() {
        for metal in METALS {
            assert_eq!(is_found(metal, |_| false), metal == Metal::Copper);
            assert!(is_found(metal, |tag| tag == ingots(metal)));
        }
    }

    #[test]
    fn the_creative_tab_hides_the_clusters_and_nuggets_of_missing_metals() {
        let items = ["tin", "silver", "lead"].map(|metal| {
            [
                format!("thaumrust_3:native_{metal}_cluster"),
                format!("thaumrust_3:{metal}_nugget"),
            ]
        });
        let items = items.concat();
        let hidden =
            |filled: &[&str]| hidden_items(|metal| is_found(metal, |tag| filled.contains(&tag)));
        assert_eq!(hidden(&[]), items);
        assert_eq!(hidden(&["c:ingots/tin"]), items[2..]);
        assert!(hidden(&["c:ingots/tin", "c:ingots/silver", "c:ingots/lead"]).is_empty());
    }

    #[test]
    fn a_found_metals_cluster_has_its_aspects() {
        for (metal, own) in [
            (Metal::Copper, Aspect::Life),
            (Metal::Tin, Aspect::Crystal),
            (Metal::Silver, Aspect::Exchange),
            (Metal::Lead, Aspect::Void),
        ] {
            let list: AspectList = [(Aspect::Metal, 12), (Aspect::Rock, 2), (own, 4)]
                .into_iter()
                .collect();
            assert_eq!(cluster_aspects(cluster(metal), |_| true), Some(list));
            assert_eq!(cluster_aspects(cluster(metal), |_| false), None);
        }
        assert_eq!(cluster_aspects("minecraft:stone", |_| true), None);
    }

    #[test]
    fn a_tags_items_come_in_order_with_those_of_inner_tags() {
        let outer = r##"{ "values": ["a:tin", "#b:tin", { "id": "c:tin", "required": false }] }"##;
        let inner = r##"{ "values": ["b:tin", "#c:ingots/tin", "a:tin"] }"##;
        let read = |tag: &str| match tag {
            "c:ingots/tin" => Some(outer.as_bytes()),
            "b:tin" => Some(inner.as_bytes()),
            _ => None,
        };
        assert_eq!(
            tag_items("c:ingots/tin", &read),
            ["a:tin", "b:tin", "c:tin"]
        );
        assert!(tag_items("c:ingots/lead", &read).is_empty());
    }

    #[test]
    fn a_cluster_smelts_to_two_of_the_first_ingot_that_exists() {
        for metal in [Metal::Tin, Metal::Silver, Metal::Lead] {
            assert!(cluster_recipes(metal, &[]).is_empty());
            let recipes = cluster_recipes(metal, &["a:x".into(), "b:x".into()]);
            assert_eq!(recipes.len(), 2);
            let first = &recipes[0].1;
            assert_eq!(recipes[0].0, format!("{}_0", path(metal)));
            assert_eq!(first["ingredient"], cluster(metal));
            assert_eq!(first["experience"], json!(2.0));
            assert_eq!(first["result"], json!({ "count": 2, "id": "a:x" }));
            let a = json!({ "type": "neoforge:item_exists", "item": "a:x" });
            let b = json!({ "type": "neoforge:item_exists", "item": "b:x" });
            assert_eq!(first["neoforge:conditions"], json!([a]));
            assert_eq!(
                recipes[1].1["neoforge:conditions"],
                json!([{ "type": "neoforge:not", "value": a }, b])
            );
        }
    }

    /// Whether the game loads a recipe, when it has only these items.
    fn loads(recipe: &Value, items: &[&str]) -> bool {
        let holds = |condition: &Value| match condition["type"].as_str() {
            Some("neoforge:not") => {
                assert_eq!(condition["value"]["type"], "neoforge:item_exists");
                !items.contains(&condition["value"]["item"].as_str().unwrap())
            }
            Some("neoforge:item_exists") => items.contains(&condition["item"].as_str().unwrap()),
            other => panic!("{other:?}"),
        };
        recipe["neoforge:conditions"]
            .as_array()
            .unwrap()
            .iter()
            .all(holds)
    }

    #[test]
    fn one_recipe_smelts_a_cluster_and_no_file_does() {
        let ingots = ["a:x".to_owned(), "b:x".to_owned()];
        for metal in [Metal::Tin, Metal::Silver, Metal::Lead] {
            for items in [&["a:x"][..], &["b:x"], &["a:x", "b:x"]] {
                let recipes = cluster_recipes(metal, &ingots);
                let made: Vec<_> = recipes.iter().filter(|(_, r)| loads(r, items)).collect();
                assert_eq!(made.len(), 1);
                assert_eq!(made[0].1["result"]["id"], items[0]);
            }
        }
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/content/data/thaumrust_3/recipe/smelting/metals"
        );
        let files = std::fs::read_dir(folder).unwrap();
        let names: Vec<_> = files.map(|file| file.unwrap().file_name()).collect();
        assert_eq!(names, ["native_copper_cluster.json"]);
    }

    #[test]
    fn with_only_an_ingot_our_nugget_is_made_and_made_back() {
        for metal in [Metal::Tin, Metal::Silver, Metal::Lead] {
            let ours = nugget(metal).unwrap();
            let recipes = nugget_recipes(metal, &["a:x".into(), "b:x".into()]);
            let made = |items: &[&str]| -> Vec<Value> {
                let loaded = recipes.iter().filter(|(_, recipe)| loads(recipe, items));
                loaded.map(|(_, recipe)| recipe["result"].clone()).collect()
            };
            let ingot = |id: &str| json!({ "count": 1, "id": id });
            let nuggets = json!({ "count": 9, "id": ours });
            assert_eq!(made(&["b:x"]), [ingot("b:x"), nuggets.clone()]);
            assert_eq!(
                made(&["a:x", "b:x"]),
                [ingot("a:x"), nuggets.clone(), nuggets]
            );
            for owner in ["a", "rustpower_2", "thermal_expansion"] {
                let other = ours.replace("thaumrust_3", owner);
                assert_eq!(made(&["a:x", &other]), [ingot("a:x")]);
            }
            assert!(made(&[]).is_empty());
        }
        assert!(nugget_recipes(Metal::Copper, &["a:x".into()]).is_empty());
    }

    #[test]
    fn another_mods_nugget_goes_before_ours_in_any_order() {
        let first = |items: &[&'static str]| others_first(items, str::to_owned);
        let (ours, other) = ("thaumrust_3:tin_nugget", "rustpower_2:tin_nugget");
        assert_eq!(first(&[ours, other]), Some(other));
        assert_eq!(first(&[other, ours]), Some(other));
        assert_eq!(first(&[ours]), Some(ours));
        assert_eq!(first(&[]), None);
    }

    #[test]
    fn the_crucible_needs_only_the_ingot_and_our_nugget_is_in_both_tags() {
        let data = concat!(env!("CARGO_MANIFEST_DIR"), "/content/data");
        let json = |path: String| -> Value {
            let text = std::fs::read_to_string(format!("{data}/{path}")).unwrap();
            serde_json::from_str(&text).unwrap()
        };
        for (name, metal) in [
            ("tin", Metal::Tin),
            ("silver", Metal::Silver),
            ("lead", Metal::Lead),
        ] {
            let recipe = json(format!("thaumrust_3/recipe/crucible/{name}_nugget.json"));
            let empty = json!({ "type": "neoforge:tag_empty", "tag": ingots(metal) });
            assert_eq!(
                recipe["neoforge:conditions"],
                json!([{ "type": "neoforge:not", "value": empty }])
            );
            let made = format!("#thaumrust_3:{name}_nuggets");
            assert_eq!(recipe["result"]["id"], *made);
            let filled = |_: &str, tag: &str| tag == ingots(metal);
            assert_eq!(bonuses().of("a:x", filled), Some(&*made));

            let ours = json(format!("thaumrust_3/tags/item/{name}_nuggets.json"));
            assert_eq!(ours["values"][0]["id"], format!("#c:nuggets/{name}"));
            let common = json(format!("c/tags/item/nuggets/{name}.json"));
            assert_eq!(common["values"], json!([nugget(metal)]));
            json(format!("thaumrust_3/horizon/item/{name}_nugget.json"));
        }
    }

    fn path(metal: Metal) -> String {
        cluster(metal).replace(':', ":smelting/metals/")
    }

    #[test]
    fn coppers_file_is_the_same_recipe() {
        let copper: Value = serde_json::from_str(COPPER).unwrap();
        let recipes = cluster_recipes(Metal::Copper, &["minecraft:copper_ingot".into()]);
        let mut made = recipes[0].1.clone();
        made.as_object_mut().unwrap().remove("neoforge:conditions");
        assert_eq!(copper, made);
    }
}
