//! The loaded arcane, infusion and crucible recipes, and how to find one.
//!
//! One recipe is one file, `data/thaumrust_3/recipe/<name>.json`:
//!
//! ```json
//! { "type": "thaumrust_3:arcane", "order": 10, "research": "TALLOW", "recipe_key": "TALLOW", "vis": 3,
//!   "pattern": ["S", "T", "T"],
//!   "key": { "S": "minecraft:string", "T": "thaumrust_3:magic_tallow" },
//!   "result": { "id": "thaumrust_3:white_tallow_candle", "count": 2 } }
//!
//! { "type": "thaumrust_3:infusion", "order": 900, "research": "GOLEMFAST", "vis": 20,
//!   "aspects": { "motion": 12 },
//!   "ingredients": ["thaumrust_3:basic_core", { "item": "minecraft:shears", "damage": "any" }],
//!   "result": { "id": "thaumrust_3:speed_core" } }
//!
//! { "type": "thaumrust_3:crucible", "order": 3, "research": "THAUMIUM", "vis": 5,
//!   "aspects": { "metal": 8, "magic": 4 },
//!   "result": { "id": "thaumrust_3:thaumium_ingot" } }
//! ```
//!
//! These show the shape; the values are not all the original's.
//!
//! - `order` (needed): the recipe's place in `Config#initRecipes`; the line number there will do. Arcane and
//!   infusion recipes share one count, crucible recipes have their own. The first match wins; equal
//!   numbers go by file id.
//! - `research`: the key that unlocks it; left out for none. `vis` (needed): the cost.
//! - `recipe_key`: the name a page of the book finds it by, the second string of the original's `add..Recipe`
//!   call. Give it only where the original does. A crucible recipe without one uses its research. If
//!   two arcane or infusion recipes have the same one, the later is found; of crucible recipes, the first.
//! - Arcane and infusion: `pattern` (1 to 3 rows of up to 3; a space is an empty cell) with `key`, or
//!   `ingredients` (1 to 9) for a shapeless one. `aspects`: infusion and crucible only, by [`Aspect::key`].
//! - An ingredient is an item id, a tag (`"#minecraft:logs"`: use it where the original takes any damage of
//!   what are now different items), or an object:
//!   - `item`: the id or tag. Do not name an item beside a tag it is in: it then counts only as itself.
//!   - `damage`: 0 if left out; `"any"` is the original's -1. A block or item without durability always has 0.
//!   - `components`: each has to be equal on the input, which may have more; of `minecraft:custom_data` the
//!     entries are compared one by one. Numbers compare by value, and `true` is 1.
//! - `with_components` beside `ingredients` (infusion only): every input must have at least one of these
//!   (the original's NBT kind).
//! - `result`: `id`, `count` (1 if left out) and `components`.

use std::collections::BTreeMap;

use rekkit_core::inventory::ItemStack;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::arcane::{ArcaneForm, ArcaneRecipe};
use super::crucible::CrucibleRecipe;
use super::grid::{CraftGrid, GRID_SIZE, GridItem, Ingredient, Pattern, Tags};
use super::infusion::{InfusionForm, InfusionRecipe};
use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;

pub const ARCANE: &str = "thaumrust_3:arcane";
pub const INFUSION: &str = "thaumrust_3:infusion";
pub const CRUCIBLE: &str = "thaumrust_3:crucible";
/// The three recipe types.
pub const TYPES: [&str; 3] = [ARCANE, INFUSION, CRUCIBLE];

const CUSTOM_DATA: &str = "minecraft:custom_data";

/// A recipe made in a grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GridRecipe {
    Arcane(ArcaneRecipe),
    Infusion(InfusionRecipe),
}

impl GridRecipe {
    pub fn research(&self) -> &str {
        match self {
            Self::Arcane(recipe) => &recipe.research,
            Self::Infusion(recipe) => &recipe.research,
        }
    }

    pub fn output(&self) -> &ItemStack {
        match self {
            Self::Arcane(recipe) => &recipe.output,
            Self::Infusion(recipe) => &recipe.output,
        }
    }

    fn ingredients(&self) -> Vec<&Ingredient> {
        match self {
            Self::Arcane(ArcaneRecipe { form, .. }) => match form {
                ArcaneForm::Shaped(pattern) => pattern.cells().iter().flatten().collect(),
                ArcaneForm::Shapeless(list) => list.iter().collect(),
            },
            Self::Infusion(InfusionRecipe { form, .. }) => match form {
                InfusionForm::Shaped(pattern) => pattern.cells().iter().flatten().collect(),
                InfusionForm::Shapeless(list) => list.iter().collect(),
                InfusionForm::ShapelessWithTags { ingredients, .. } => ingredients.iter().collect(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GridEntry {
    order: i64,
    id: String,
    recipe_key: Option<String>,
    recipe: GridRecipe,
}

/// All loaded recipes, in their fixed order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecipeBook {
    grid: Vec<GridEntry>,
    crucible: Vec<CrucibleRecipe>,
}

impl RecipeBook {
    /// Reads recipe files, each an id with its JSON. Gives the book, and for each
    /// file left out its id and why.
    pub fn load<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a Value)>,
    ) -> (Self, Vec<(String, String)>) {
        let mut grid = Vec::new();
        let mut crucible = Vec::new();
        let mut refused = Vec::new();
        for (id, json) in files {
            match read(id, json) {
                Ok(Loaded::Grid(entry)) => grid.push(entry),
                Ok(Loaded::Crucible(order, recipe)) => {
                    crucible.push((order, id.to_owned(), recipe));
                }
                Err(why) => refused.push((id.to_owned(), why)),
            }
        }
        grid.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
        crucible.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        let crucible = crucible.into_iter().map(|(_, _, recipe)| recipe).collect();
        (Self { grid, crucible }, refused)
    }

    /// The arcane and infusion recipes.
    pub fn grid_recipes(&self) -> impl Iterator<Item = &GridRecipe> {
        self.grid.iter().map(|entry| &entry.recipe)
    }

    /// The crucible recipes, for [`choose`](super::crucible_choice::choose).
    pub fn crucible_recipes(&self) -> &[CrucibleRecipe] {
        &self.crucible
    }

    /// The first arcane recipe the grid makes. `in_tag` says whether an item (its
    /// id) is in a tag (without the `#`).
    pub fn find_arcane(
        &self,
        grid: &CraftGrid,
        is_complete: impl Fn(&str) -> bool,
        in_tag: impl Fn(&str, &str) -> bool,
    ) -> Option<&ArcaneRecipe> {
        self.grid_recipes().find_map(|recipe| match recipe {
            GridRecipe::Arcane(arcane) => arcane
                .matches(&named_by_tag(grid, recipe, &in_tag), &is_complete)
                .then_some(arcane),
            GridRecipe::Infusion(_) => None,
        })
    }

    /// The first infusion recipe the grid makes, as [`find_arcane`](Self::find_arcane).
    pub fn find_infusion(
        &self,
        grid: &CraftGrid,
        is_complete: impl Fn(&str) -> bool,
        in_tag: impl Fn(&str, &str) -> bool,
    ) -> Option<&InfusionRecipe> {
        self.grid_recipes().find_map(|recipe| match recipe {
            GridRecipe::Infusion(infusion) => infusion
                .matches(&named_by_tag(grid, recipe, &in_tag), &is_complete)
                .then_some(infusion),
            GridRecipe::Arcane(_) => None,
        })
    }

    /// The first arcane or infusion recipe that makes the item.
    pub fn grid_recipe_of(&self, item: &str) -> Option<&GridRecipe> {
        self.grid_recipes()
            .find(|recipe| recipe.output().item_id == item)
    }

    /// The first crucible recipe that makes the item.
    pub fn crucible_recipe_of(&self, item: &str) -> Option<&CrucibleRecipe> {
        self.crucible
            .iter()
            .find(|recipe| recipe.output.item_id == item)
    }

    /// The research of the first arcane or infusion recipe that makes the item, ""
    /// if none does (`getCraftingRecipeKey`).
    pub fn research_of(&self, item: &str) -> &str {
        self.grid_recipe_of(item).map_or("", GridRecipe::research)
    }

    /// The arcane and infusion recipes a research unlocks.
    pub fn grid_recipes_for_research<'a>(
        &'a self,
        research: &'a str,
    ) -> impl Iterator<Item = &'a GridRecipe> {
        self.grid_recipes()
            .filter(move |recipe| recipe.research() == research)
    }

    /// The crucible recipes a research unlocks.
    pub fn crucible_recipes_for_research<'a>(
        &'a self,
        research: &'a str,
    ) -> impl Iterator<Item = &'a CrucibleRecipe> {
        self.crucible
            .iter()
            .filter(move |recipe| recipe.research == research)
    }

    /// What the book opens for an item on a page: the own key of its crucible
    /// recipe, else [`research_of`](Self::research_of) (`findRecipeReference`).
    pub fn reference_of(&self, item: &str) -> &str {
        match self.crucible_recipe_of(item) {
            Some(recipe) => &recipe.key,
            None => self.research_of(item),
        }
    }

    /// The arcane or infusion recipe a page names. The last one, as each
    /// takes the key over from the one before.
    pub fn grid_recipe_for(&self, recipe_key: &str) -> Option<&GridRecipe> {
        self.grid
            .iter()
            .rev()
            .find(|entry| entry.recipe_key.as_deref() == Some(recipe_key))
            .map(|entry| &entry.recipe)
    }

    /// The crucible recipe a page names: the first with the key.
    pub fn crucible_recipe_for(&self, recipe_key: &str) -> Option<&CrucibleRecipe> {
        self.crucible.iter().find(|recipe| recipe.key == recipe_key)
    }
}

/// The grid as a recipe with tags sees it: an item in one of the recipe's tags
/// is called by the tag, unless the recipe also asks for that very item.
fn named_by_tag(
    grid: &CraftGrid,
    recipe: &GridRecipe,
    in_tag: impl Fn(&str, &str) -> bool,
) -> CraftGrid {
    let ingredients = recipe.ingredients();
    let mut grid = grid.clone();
    for input in grid.cells.iter_mut().flatten() {
        if ingredients.iter().any(|wanted| wanted.item == input.item) {
            continue;
        }
        let tag = ingredients.iter().find(|wanted| {
            let tag = wanted.item.strip_prefix('#');
            tag.is_some_and(|tag| in_tag(&input.item, tag))
        });
        if let Some(tag) = tag {
            input.item.clone_from(&tag.item);
        }
    }
    grid
}

/// A stack as the recipes see it. Its components are read from
/// [`ItemStack::extra`].
pub fn grid_item(stack: &ItemStack) -> GridItem {
    let extra = stack.extra.as_deref();
    let typed: Option<Value> = extra.and_then(|text| serde_json::from_str(text).ok());
    let components = typed.map(|typed| plain_entries(&typed)).unwrap_or_default();
    GridItem {
        item: stack.item_id.clone(),
        damage: stack.damage,
        tags: tags(&components),
    }
}

/// Components as the matching's tags: one each, and one for each entry of
/// `minecraft:custom_data`.
fn tags(components: &Map<String, Value>) -> Tags {
    let mut tags = Tags::new();
    for (name, value) in components {
        match value {
            Value::Object(entries) if name == CUSTOM_DATA => {
                for (entry, value) in entries {
                    tags.insert(format!("{name}/{entry}"), comparable(value).to_string());
                }
            }
            _ => {
                tags.insert(name.clone(), comparable(value).to_string());
            }
        }
    }
    tags
}

/// The value with its fields sorted, `true` as 1, and whole numbers without a
/// fraction, so that equal values have equal text.
fn comparable(value: &Value) -> Value {
    match value {
        Value::Bool(b) => json!(i64::from(*b)),
        Value::Number(n) => match n.as_f64() {
            Some(f) if n.is_f64() && f.fract() == 0.0 && f.abs() < 1e15 => json!(f as i64),
            // A data file's 0.1 and the game's 32-bit 0.1 are the same.
            Some(f) if n.is_f64() => json!(f as f32),
            _ => value.clone(),
        },
        Value::Array(list) => list.iter().map(comparable).collect(),
        Value::Object(entries) => {
            let sorted: BTreeMap<_, _> = entries.iter().collect();
            let sorted = sorted.into_iter();
            Value::Object(sorted.map(|(k, v)| (k.clone(), comparable(v))).collect())
        }
        _ => value.clone(),
    }
}

/// A compound of [`ItemStack::extra`] (`[name, [NBT type, value]]` pairs) as plain JSON.
fn plain_entries(typed: &Value) -> Map<String, Value> {
    let pairs = typed.as_array().into_iter().flatten();
    pairs
        .filter_map(|pair| Some((pair[0].as_str()?.to_owned(), plain(&pair[1]))))
        .collect()
}

/// Floats and doubles are kept as their bits, in types 5 and 6.
fn plain(typed: &Value) -> Value {
    let value = &typed[1];
    match typed[0].as_u64() {
        Some(5) => json!(f32::from_bits(value.as_u64().unwrap_or(0) as u32)),
        Some(6) => json!(f64::from_bits(value.as_u64().unwrap_or(0))),
        Some(9) => value.as_array().into_iter().flatten().map(plain).collect(),
        Some(10) => Value::Object(plain_entries(value)),
        _ => value.clone(),
    }
}

/// Plain JSON components as the text of [`ItemStack::extra`].
fn typed_entries(entries: &Map<String, Value>) -> Value {
    entries.iter().map(|(k, v)| json!([k, typed(v)])).collect()
}

fn typed(value: &Value) -> Value {
    match value {
        Value::Null => json!([10, []]),
        Value::Bool(b) => json!([1, i8::from(*b)]),
        Value::Number(n) => match n.as_i64() {
            Some(n) if i32::try_from(n).is_ok() => json!([3, n]),
            Some(n) => json!([4, n]),
            None => json!([6, n.as_f64().unwrap_or(0.0).to_bits()]),
        },
        Value::String(text) => json!([8, text]),
        Value::Array(list) => json!([9, list.iter().map(typed).collect::<Value>()]),
        Value::Object(entries) => json!([10, typed_entries(entries)]),
    }
}

/// A recipe file. Fields of the game itself, such as load conditions, are let through.
#[derive(Deserialize)]
struct File {
    r#type: String,
    order: i64,
    #[serde(default)]
    research: String,
    recipe_key: Option<String>,
    vis: u32,
    aspects: Option<BTreeMap<String, i32>>,
    pattern: Option<Vec<String>>,
    key: Option<BTreeMap<String, IngredientJson>>,
    ingredients: Option<Vec<IngredientJson>>,
    with_components: Option<Map<String, Value>>,
    result: ResultJson,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultJson {
    id: String,
    #[serde(default = "one")]
    count: u32,
    #[serde(default)]
    components: Map<String, Value>,
}

fn one() -> u32 {
    1
}

#[derive(Deserialize)]
#[serde(untagged)]
enum IngredientJson {
    Id(String),
    Full(FullIngredient),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FullIngredient {
    item: String,
    damage: Option<Value>,
    #[serde(default)]
    components: Map<String, Value>,
}

enum Loaded {
    Grid(GridEntry),
    Crucible(i64, CrucibleRecipe),
}

enum Form {
    Shaped(Pattern),
    Shapeless(Vec<Ingredient>),
}

fn read(id: &str, json: &Value) -> Result<Loaded, String> {
    let file = File::deserialize(json).map_err(|error| error.to_string())?;
    let output = output(&file.result)?;
    let aspects = file.aspects.as_ref().map(aspects).transpose()?;
    if file.r#type != INFUSION && file.with_components.is_some() {
        return Err("`with_components` is for infusion recipes".into());
    }
    let recipe = match file.r#type.as_str() {
        CRUCIBLE => {
            if file.pattern.is_some() || file.key.is_some() || file.ingredients.is_some() {
                return Err("a crucible recipe has no ingredients".into());
            }
            let aspects = aspects.filter(|list| !list.is_empty());
            let aspects = aspects.ok_or("a crucible recipe needs `aspects`")?;
            let mut recipe = CrucibleRecipe::new(file.research, output, aspects, file.vis);
            if let Some(key) = file.recipe_key {
                recipe = recipe.with_key(key);
            }
            return Ok(Loaded::Crucible(file.order, recipe));
        }
        ARCANE => {
            if aspects.is_some() {
                return Err("an arcane recipe has no `aspects`".into());
            }
            GridRecipe::Arcane(ArcaneRecipe {
                form: match form(&file)? {
                    Form::Shaped(pattern) => ArcaneForm::Shaped(pattern),
                    Form::Shapeless(ingredients) => ArcaneForm::Shapeless(ingredients),
                },
                research: file.research,
                vis: file.vis,
                output,
            })
        }
        INFUSION => GridRecipe::Infusion(InfusionRecipe {
            form: match (form(&file)?, &file.with_components) {
                (Form::Shaped(pattern), None) => InfusionForm::Shaped(pattern),
                (Form::Shapeless(ingredients), None) => InfusionForm::Shapeless(ingredients),
                (Form::Shapeless(ingredients), Some(any)) => InfusionForm::ShapelessWithTags {
                    ingredients,
                    tags: tags(any).into_iter().collect(),
                },
                (Form::Shaped(_), Some(_)) => {
                    return Err("`with_components` goes with `ingredients`".into());
                }
            },
            aspects: aspects.ok_or("an infusion recipe needs `aspects`")?,
            research: file.research,
            vis: file.vis,
            output,
        }),
        other => return Err(format!("unknown type {other}")),
    };
    Ok(Loaded::Grid(GridEntry {
        order: file.order,
        id: id.to_owned(),
        recipe_key: file.recipe_key,
        recipe,
    }))
}

fn output(result: &ResultJson) -> Result<ItemStack, String> {
    if result.count == 0 {
        return Err("the result's count is 0".into());
    }
    let mut output = ItemStack::new(&result.id, result.count);
    if !result.components.is_empty() {
        output.extra = Some(typed_entries(&result.components).to_string());
    }
    Ok(output)
}

fn aspects(amounts: &BTreeMap<String, i32>) -> Result<AspectList, String> {
    let read = |(key, amount): (&String, &i32)| {
        let aspect = Aspect::from_key(key).ok_or_else(|| format!("unknown aspect {key}"))?;
        if *amount <= 0 {
            return Err(format!("{key} needs an amount above 0"));
        }
        Ok((aspect, *amount))
    };
    amounts.iter().map(read).collect()
}

fn form(file: &File) -> Result<Form, String> {
    match (&file.pattern, &file.key, &file.ingredients) {
        (Some(rows), Some(key), None) => shaped(rows, key).map(Form::Shaped),
        (None, None, Some(list)) => {
            if list.is_empty() || list.len() > GRID_SIZE * GRID_SIZE {
                return Err("`ingredients` takes 1 to 9".into());
            }
            let list = list.iter().map(ingredient).collect::<Result<_, _>>()?;
            Ok(Form::Shapeless(list))
        }
        _ => Err("give `pattern` and `key`, or `ingredients`".into()),
    }
}

fn shaped(rows: &[String], key: &BTreeMap<String, IngredientJson>) -> Result<Pattern, String> {
    let mut symbols = Vec::new();
    for (symbol, wanted) in key {
        let mut chars = symbol.chars();
        match (chars.next(), chars.next()) {
            (Some(symbol), None) if symbol != ' ' => symbols.push((symbol, ingredient(wanted)?)),
            _ => return Err(format!("`{symbol}` is not a symbol")),
        }
    }
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let used: Vec<char> = rows.concat().chars().filter(|c| *c != ' ').collect();
    if let Some(unknown) = used.iter().find(|c| symbols.iter().all(|(s, _)| s != *c)) {
        return Err(format!("`{unknown}` is not in `key`"));
    }
    if let Some((unused, _)) = symbols.iter().find(|(s, _)| !used.contains(s)) {
        return Err(format!("`{unused}` is not in `pattern`"));
    }
    let pattern = Pattern::new(&rows, &symbols);
    if used.is_empty() || pattern.width() > GRID_SIZE || pattern.height() > GRID_SIZE {
        return Err("`pattern` takes 1 to 3 rows of up to 3".into());
    }
    Ok(pattern)
}

fn ingredient(json: &IngredientJson) -> Result<Ingredient, String> {
    let full = match json {
        IngredientJson::Id(item) => return Ok(Ingredient::new(item, 0)),
        IngredientJson::Full(full) => full,
    };
    let mut wanted = match &full.damage {
        None => Ingredient::new(&full.item, 0),
        Some(Value::String(any)) if any == "any" => Ingredient::any_damage(&full.item),
        Some(damage) => {
            let damage = damage.as_u64().and_then(|n| u16::try_from(n).ok());
            let damage = damage.ok_or("`damage` is a number or \"any\"")?;
            Ingredient::new(&full.item, damage)
        }
    };
    wanted.tags = tags(&full.components);
    Ok(wanted)
}

#[cfg(test)]
mod tests {
    use super::super::grid::test_grid::grid;
    use super::*;

    fn book(files: &[(&str, Value)]) -> RecipeBook {
        let (book, refused) = RecipeBook::load(files.iter().map(|(id, json)| (*id, json)));
        assert_eq!(refused, []);
        book
    }

    fn why(json: Value) -> String {
        let (book, mut refused) = RecipeBook::load([("t:x", &json)]);
        assert_eq!(book, RecipeBook::default());
        refused.remove(0).1
    }

    fn arcane(order: i64, research: &str, key: Option<&str>, result: &str) -> Value {
        let mut json = json!({
            "type": ARCANE, "order": order, "research": research, "vis": 1,
            "ingredients": ["t:dye"], "result": { "id": result },
        });
        if let Some(key) = key {
            json["recipe_key"] = json!(key);
        }
        json
    }

    fn no_tags(_: &str, _: &str) -> bool {
        false
    }

    /// The examples at the top of this file.
    fn examples() -> Vec<(String, Value)> {
        let source = include_str!("book.rs");
        let start = source.find("//! ```json").unwrap();
        let text = &source[start + "//! ```json".len()..];
        let text = text[..text.find("//! ```").unwrap()].replace("//!", "");
        let files = serde_json::Deserializer::from_str(&text).into_iter::<Value>();
        let files = files.map(Result::unwrap).enumerate();
        files.map(|(i, json)| (format!("t:{i}"), json)).collect()
    }

    /// The shipped files of our three types under `dir`, each with its path.
    fn shipped(dir: &std::path::Path, found: &mut Vec<(String, Value)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                shipped(&path, found);
                continue;
            }
            let json: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            if TYPES.iter().any(|kind| json["type"] == *kind) {
                found.push((path.display().to_string().replace('\\', "/"), json));
            }
        }
    }

    /// What the contract's facts and a file both say of a recipe. Of the ingredients of a shapeless one only
    /// how many: the file may name a tag.
    fn summary(kind: &str, result: &Value, count: &Value, recipe: &Value, loose: &Value) -> String {
        let or = |value: &Value, or: Value| if value.is_null() { or } else { value.clone() };
        json!([
            kind,
            result,
            or(count, json!(1)),
            recipe["research"],
            recipe["vis"],
            or(&recipe["aspects"], json!({})),
            recipe["pattern"],
            loose.as_array().map(Vec::len),
        ])
        .to_string()
    }

    #[test]
    fn every_shipped_recipe_loads_and_the_blocks_are_the_originals() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        shipped(&root.join("content/data/thaumrust_3/recipe"), &mut files);
        let (book, refused) = RecipeBook::load(files.iter().map(|(id, json)| (&**id, json)));
        assert_eq!(refused, []);
        let loaded = book.grid_recipes().count() + book.crucible_recipes().len();
        assert_eq!(loaded, files.len());

        let facts = root.join("../../planning/mods/thaumrust_3.contract/block_recipes.json");
        let facts: Value = serde_json::from_slice(&std::fs::read(facts).unwrap()).unwrap();
        let facts = facts["facts"]["a"]["recipes"].as_array().unwrap().iter();
        let facts = facts.filter(|fact| fact["kind"] == "arcane" || fact["kind"] == "infusion");
        let mut wanted: Vec<_> = facts
            .map(|fact| {
                let kind = format!("thaumrust_3:{}", fact["kind"].as_str().unwrap());
                let (result, count) = (&fact["result"], &fact["count"]);
                summary(&kind, result, count, fact, &fact["shapeless"])
            })
            .collect();
        let blocks = files.iter().filter(|(path, _)| path.contains("/blocks/"));
        let mut made: Vec<_> = blocks
            .map(|(_, json)| {
                let kind = json["type"].as_str().unwrap();
                let result = &json["result"];
                summary(
                    kind,
                    &result["id"],
                    &result["count"],
                    json,
                    &json["ingredients"],
                )
            })
            .collect();
        wanted.sort();
        made.sort();
        assert_eq!(made, wanted);
    }

    #[test]
    fn one_recipe_of_each_kind_loads_and_is_found() {
        let files = examples();
        assert_eq!(files.len(), 3);
        let (book, refused) = RecipeBook::load(files.iter().map(|(id, json)| (&**id, json)));
        assert_eq!(refused, []);

        let candle = book.grid_recipe_for("TALLOW").unwrap();
        let GridRecipe::Arcane(recipe) = candle else {
            panic!("{candle:?}")
        };
        assert_eq!((recipe.vis, recipe.output.count), (3, 2));
        let white = "thaumrust_3:white_tallow_candle";
        assert_eq!(book.grid_recipe_of(white), Some(candle));
        assert_eq!(book.research_of(white), "TALLOW");
        let symbols = [
            ('s', GridItem::new("minecraft:string", 0)),
            ('t', GridItem::new("thaumrust_3:magic_tallow", 0)),
        ];
        let column = grid([" s ", " t ", " t "], &symbols);
        let done = |key: &str| key == "TALLOW";
        assert_eq!(book.find_arcane(&column, done, no_tags), Some(recipe));
        assert_eq!(book.find_arcane(&column, |_| false, no_tags), None);
        assert_eq!(book.find_infusion(&column, |_| true, no_tags), None);

        let symbols = [
            ('c', GridItem::new("thaumrust_3:basic_core", 0)),
            ('s', GridItem::new("minecraft:shears", 77)),
        ];
        let both = grid(["  s", "   ", "c  "], &symbols);
        let core = book.find_infusion(&both, |_| true, no_tags).unwrap();
        assert_eq!((core.vis, core.aspects.amount(Aspect::Motion)), (20, 12));
        assert_eq!(book.research_of("thaumrust_3:speed_core"), "GOLEMFAST");
        // It has no `recipe_key`, so no page names it.
        assert_eq!(book.grid_recipe_for("GOLEMFAST"), None);

        let ingot = "thaumrust_3:thaumium_ingot";
        let thaumium = book.crucible_recipe_for("THAUMIUM").unwrap();
        assert_eq!(book.crucible_recipe_of(ingot), Some(thaumium));
        assert_eq!(book.crucible_recipes(), std::slice::from_ref(thaumium));
        assert_eq!(thaumium.aspects.amount(Aspect::Metal), 8);
        assert_eq!(book.reference_of(ingot), "THAUMIUM");
        assert_eq!(book.research_of(ingot), "");
        assert_eq!(book.reference_of("t:nothing"), "");
    }

    #[test]
    fn the_order_is_fixed_whatever_order_the_files_come_in() {
        let mut files = vec![
            ("t:a", arcane(9, "LAST", Some("PAGE"), "t:candle")),
            ("t:c", arcane(2, "SECOND", None, "t:candle")),
            ("t:b", arcane(2, "FIRST", Some("PAGE"), "t:candle")),
        ];
        for _ in 0..3 {
            files.rotate_left(1);
            let book = book(&files);
            let order: Vec<_> = book.grid_recipes().map(GridRecipe::research).collect();
            assert_eq!(order, ["FIRST", "SECOND", "LAST"]);
            // The first by its result and in the grid, the last by its page.
            assert_eq!(book.research_of("t:candle"), "FIRST");
            let dye = grid(["d  ", "   ", "   "], &[('d', GridItem::new("t:dye", 0))]);
            let found = book.find_arcane(&dye, |key| key != "FIRST", no_tags);
            assert_eq!(found.unwrap().research, "SECOND");
            assert_eq!(book.grid_recipe_for("PAGE").unwrap().research(), "LAST");
            assert_eq!(book.grid_recipes_for_research("SECOND").count(), 1);
            assert_eq!(book.grid_recipes_for_research("PAGE").count(), 0);
        }
    }

    #[test]
    fn a_crucible_recipe_can_have_a_key_of_its_own() {
        let file = |order: i64, key: &str, result: &str| {
            json!({ "type": CRUCIBLE, "order": order, "research": "TRANS", "recipe_key": key,
                "vis": 5, "aspects": { "metal": 2 }, "result": { "id": result } })
        };
        let book = book(&[
            ("t:a", file(2, "TIN", "t:late")),
            ("t:b", file(1, "TIN", "t:tin")),
        ]);
        let tin = book.crucible_recipe_for("TIN").unwrap();
        assert_eq!((&*tin.output.item_id, &*tin.research), ("t:tin", "TRANS"));
        assert_eq!(book.crucible_recipe_for("TRANS"), None);
        assert_eq!(book.reference_of("t:tin"), "TIN");
        // By research they come in their order; a page's key is no research.
        let results = |research| -> Vec<&str> {
            let recipes = book.crucible_recipes_for_research(research);
            recipes.map(|r| &*r.output.item_id).collect()
        };
        assert_eq!(results("TRANS"), ["t:tin", "t:late"]);
        assert!(results("TIN").is_empty());
    }

    #[test]
    fn a_tag_takes_each_of_its_items_but_not_one_the_recipe_names() {
        let json = json!({ "type": ARCANE, "order": 1, "vis": 1,
            "ingredients": ["#t:logs", "#t:logs", "t:oak"], "result": { "id": "t:x" } });
        let book = book(&[("t:x", json)]);
        let in_tag = |item: &str, tag: &str| {
            tag == "t:logs" && ["t:oak", "t:birch", "t:pine"].contains(&item)
        };
        let symbols = [
            ('o', GridItem::new("t:oak", 0)),
            ('b', GridItem::new("t:birch", 0)),
            ('p', GridItem::new("t:pine", 0)),
            ('s', GridItem::new("t:stone", 0)),
        ];
        let found = |row| {
            let grid = grid([row, "   ", "   "], &symbols);
            book.find_arcane(&grid, |_| false, in_tag).is_some()
        };
        assert!(found("obp"));
        assert!(found("bbo"));
        assert!(!found("bbp"));
        assert!(!found("obs"));
    }

    #[test]
    fn components_are_compared_and_kept() {
        let json = json!({ "type": INFUSION, "order": 1, "vis": 1, "aspects": { "magic": 1 },
            "ingredients": [{ "item": "t:jar", "components": {
                "t:full": true, "minecraft:custom_data": { "tier": 2, "size": 0.1 } } }],
            "result": { "id": "t:x", "components": {
                "t:full": true, "minecraft:custom_data": { "tier": 2, "size": 0.5 } } } });
        let book = book(&[("t:x", json)]);
        let found = |extra: Value| {
            let mut jar = ItemStack::new("t:jar", 5);
            jar.extra = Some(extra.to_string());
            let mut grid = CraftGrid::default();
            grid.cells[4] = Some(grid_item(&jar));
            book.find_infusion(&grid, |_| false, no_tags).cloned()
        };
        // As the game keeps them: bytes, 32-bit floats, and entries of its own.
        let size = json!([5, 0.1f32.to_bits()]);
        let data = json!([10, [["size", size], ["tier", [1, 2]], ["own", [8, "x"]]]]);
        let full = json!([["minecraft:custom_data", data], ["t:full", [1, 1]]]);
        let made = found(full).unwrap();
        assert_eq!(found(json!([["minecraft:custom_data", data]])), None);
        assert_eq!(found(json!([["t:full", [1, 1]]])), None);
        let made = grid_item(&made.output).tags;
        assert_eq!(made["t:full"], "1");
        assert_eq!(made["minecraft:custom_data/tier"], "2");
        assert_eq!(made["minecraft:custom_data/size"], "0.5");
    }

    #[test]
    fn the_component_kind_needs_one_of_them_on_every_input() {
        let json = json!({ "type": INFUSION, "order": 1, "vis": 1, "aspects": { "magic": 1 },
            "ingredients": ["t:a", "t:b"], "with_components": { "t:one": 1, "t:two": 2 },
            "result": { "id": "t:x" } });
        let book = book(&[("t:x", json)]);
        let found = |b: GridItem| {
            let a = GridItem::new("t:a", 0).with_tag("t:one", "1");
            let grid = grid(["ab ", "   ", "   "], &[('a', a), ('b', b)]);
            book.find_infusion(&grid, |_| false, no_tags).is_some()
        };
        assert!(found(GridItem::new("t:b", 0).with_tag("t:two", "2")));
        assert!(!found(GridItem::new("t:b", 0).with_tag("t:two", "1")));
        assert!(!found(GridItem::new("t:b", 0)));
    }

    #[test]
    fn a_wrong_file_is_left_out_with_the_reason() {
        for (changes, part) in [
            (json!({ "type": "t:other" }), "unknown type"),
            (json!({ "vis": null }), "null"),
            (json!({ "aspects": { "metal": 1 } }), "no `aspects`"),
            (json!({ "pattern": ["a"] }), "or `ingredients`"),
            (json!({ "ingredients": [] }), "1 to 9"),
            (
                json!({ "ingredients": [{ "item": "t:a", "damage": -1 }] }),
                "any",
            ),
            (json!({ "with_components": {} }), "infusion"),
            (json!({ "result": { "id": "t:x", "count": 0 } }), "count"),
            (json!({ "type": INFUSION }), "needs `aspects`"),
            (
                json!({ "type": INFUSION, "aspects": { "metl": 1 } }),
                "metl",
            ),
            (
                json!({ "type": INFUSION, "aspects": { "metal": 0 } }),
                "above 0",
            ),
            (json!({ "type": CRUCIBLE }), "no ingredients"),
        ] {
            let mut json = arcane(1, "R", None, "t:x");
            for (field, value) in changes.as_object().unwrap() {
                json[field] = value.clone();
            }
            let why = why(json);
            assert!(why.contains(part), "{changes}: {why}");
        }
    }

    #[test]
    fn a_wrong_pattern_is_refused() {
        for (pattern, key, part) in [
            (json!(["ab"]), json!({ "a": "t:a" }), "`b` is not in `key`"),
            (
                json!(["a"]),
                json!({ "a": "t:a", "b": "t:b" }),
                "`b` is not in `pattern`",
            ),
            (json!(["aaaa"]), json!({ "a": "t:a" }), "up to 3"),
            (json!([]), json!({}), "1 to 3"),
            (json!(["a"]), json!({ "ab": "t:a" }), "not a symbol"),
        ] {
            let why = why(
                json!({ "type": ARCANE, "order": 1, "vis": 1, "pattern": pattern,
                "key": key, "result": { "id": "t:x" } }),
            );
            assert!(why.contains(part), "{pattern}: {why}");
        }
    }
}
