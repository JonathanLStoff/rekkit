//! Glue for the aspects of any item: gives `tc::aspects::derive` the game's
//! recipes, tags and container items, and looks stacks up.
//!
//! [`on_server`] and [`on_client`] are the calls for everyone else. Recipes are
//! gathered at the first look-up after a change, and an item's aspects are worked
//! out when someone asks for them.

use std::sync::{Arc, PoisonError, RwLock};

use mod_api::*;
use serde_json::{Map, Value};
use tc::aspects::bonus::{self, Gear, with_bonus};
use tc::aspects::derive::{Game, Input, ItemAspects, Kind, Recipe as Source, Recipes};
use tc::aspects::list::AspectList;
use tc::aspects::table::{AspectTable, Facts, Item};
use tc::recipes::arcane::ArcaneForm;
use tc::recipes::book::{GridRecipe, RecipeBook};
use tc::recipes::grid;
use tc::recipes::infusion::InfusionForm;

use super::aspect_table::{self, GameFacts};
use super::{recipe_types, smelting_bonus};

const CUSTOM_DATA: &str = "minecraft:custom_data";

/// Whether to count what a stack's gear and enchantments add. The crucible, the
/// research table and the hover display do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bonus {
    With,
    Without,
}

/// What look-ups on one side need.
struct Known {
    table: Arc<AspectTable>,
    recipes: Recipes,
}

type Cache = RwLock<Option<Arc<Known>>>;

/// In single player both sides are in one process and can differ.
static SERVER: Cache = RwLock::new(None);
static CLIENT: Cache = RwLock::new(None);

/// The aspects of one of `stack` by the server's recipes, at most five; empty for none.
pub fn on_server(host: &dyn Host, stack: &ItemStack, bonus: Bonus) -> AspectList {
    let known = cached(&SERVER, || Known {
        table: aspect_table::server_table(),
        recipes: gather(host, &recipe_types::server_book(host)),
    });
    look_up(host, &known, stack, bonus)
}

/// The same on the client, by what its server sent.
pub fn on_client(host: &dyn ClientHost, stack: &ItemStack, bonus: Bonus) -> AspectList {
    let known = cached(&CLIENT, || Known {
        table: aspect_table::client_table(),
        recipes: gather(host, &recipe_types::client_book(host)),
    });
    look_up(host, &known, stack, bonus)
}

/// The recipes, the tags or the table changed.
pub fn forget() {
    for cache in [&SERVER, &CLIENT] {
        *cache.write().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

fn cached(cache: &Cache, make: impl FnOnce() -> Known) -> Arc<Known> {
    let known = cache.read().unwrap_or_else(PoisonError::into_inner).clone();
    known.unwrap_or_else(|| {
        let known = Arc::new(make());
        *cache.write().unwrap_or_else(PoisonError::into_inner) = Some(known.clone());
        known
    })
}

fn look_up(host: &dyn Host, known: &Known, stack: &ItemStack, bonus: Bonus) -> AspectList {
    let id = stack.item().id(host);
    let components = stack.components().map(|c| aspect_table::object(c.as_nbt()));
    let item = Item {
        id: &id,
        components: components.as_ref().unwrap_or(&Value::Null),
    };
    let game = FromGame(host);
    let list = smelting_bonus::cluster_aspects(host, &id)
        .or_else(|| ItemAspects::new(&known.table, &known.recipes, &game).of(item));
    match bonus {
        Bonus::Without => list.unwrap_or_default(),
        Bonus::With => {
            let gear = bonus::gear(&id).or_else(|| other_gear(host, stack.item(), &id));
            with_bonus(list, item, gear)
        }
    }
}

struct FromGame<'a>(&'a dyn Host);

impl Game for FromGame<'_> {
    fn in_tag(&self, item: &str, tag: &str) -> bool {
        GameFacts(self.0).in_tag(item, tag)
    }

    fn container(&self, item: &str) -> Option<String> {
        let item = self.0.item_key(&Identifier::parse(item).ok()?)?;
        let left = self.0.item_crafting_remainder(&ItemStack::of(item))?;
        Some(left.item().id(self.0))
    }
}

// Recipes.

fn gather(host: &dyn Host, book: &RecipeBook) -> Recipes {
    let crafting = host.recipes_of_type("minecraft:crafting");
    let crafting = crafting.iter().filter_map(|recipe| by_hand(host, recipe));
    let own = from_book(book, &|tag| items_of(host, tag));
    Recipes::new(own.into_iter().chain(crafting))
}

/// The items of a tag, in its order.
fn items_of(host: &dyn Host, tag: &str) -> Vec<String> {
    let find = || {
        let tags = host.tags();
        tags.items(tags.key(&Identifier::parse(tag).ok()?)?)
    };
    let items = find().unwrap_or_default();
    items.into_iter().map(|item| item.id(host)).collect()
}

/// None for the special ones (dyeing, repairing): they make no fixed item.
fn by_hand(host: &dyn Host, recipe: &Recipe) -> Option<Source> {
    let result = recipe.results.first()?;
    Some(Source {
        kind: Kind::Crafting,
        output: result.item().id(host),
        count: result.count(),
        ingredients: recipe
            .ingredients
            .iter()
            .map(|ingredient| taken(ingredient, &recipe.json))
            .collect(),
        cost: 0,
        aspects: AspectList::new(),
    })
}

/// The items a crafting ingredient takes, with the components it asks for.
/// Those are in the recipe's file: `Ingredient::rule` is a type mods cannot name.
fn taken(ingredient: &Ingredient, file: &Value) -> Vec<Input> {
    let components = match &ingredient.rule {
        Some(_) => asked_components(file, &ingredient.order).unwrap_or_default(),
        None => Value::Null,
    };
    with_components(ingredient.order.iter().cloned(), &components)
}

/// What the first `neoforge:components` ingredient in `file` for one of `items` asks for.
fn asked_components(file: &Value, items: &[String]) -> Option<Value> {
    let inside = match file {
        Value::Object(fields) => {
            let named = |value: &Value| {
                value
                    .as_str()
                    .is_some_and(|id| items.iter().any(|i| i == id))
            };
            let is_for = |wanted: &Value| match wanted {
                Value::Array(ids) => ids.iter().any(named),
                one => named(one),
            };
            if let (Some(components), Some(wanted)) =
                (fields.get("components"), fields.get("items"))
                && is_for(wanted)
            {
                return Some(components.clone());
            }
            fields.values().collect::<Vec<_>>()
        }
        Value::Array(values) => values.iter().collect(),
        _ => return None,
    };
    inside
        .into_iter()
        .find_map(|value| asked_components(value, items))
}

fn with_components(ids: impl IntoIterator<Item = String>, components: &Value) -> Vec<Input> {
    ids.into_iter()
        .map(|id| Input {
            id,
            components: components.clone(),
        })
        .collect()
}

/// The mod's own recipes. `items_of` gives the items of a tag.
fn from_book(book: &RecipeBook, items_of: &dyn Fn(&str) -> Vec<String>) -> Vec<Source> {
    let shaped = |pattern: &grid::Pattern| -> Vec<Vec<Input>> {
        let filled = pattern.cells().iter().flatten();
        filled.map(|wanted| inputs(wanted, items_of)).collect()
    };
    let shapeless = |wanted: &[grid::Ingredient]| -> Vec<Vec<Input>> {
        wanted.iter().map(|one| inputs(one, items_of)).collect()
    };
    let crucible = book.crucible_recipes().iter().map(|recipe| Source {
        kind: Kind::Crucible,
        output: recipe.output.item_id.clone(),
        count: recipe.output.count,
        ingredients: Vec::new(),
        cost: recipe.vis,
        aspects: recipe.aspects.clone(),
    });
    let grid = book.grid_recipes().map(|recipe| {
        let (kind, ingredients, cost, aspects) = match recipe {
            GridRecipe::Arcane(arcane) => {
                let ingredients = match &arcane.form {
                    ArcaneForm::Shaped(pattern) => shaped(pattern),
                    ArcaneForm::Shapeless(wanted) => shapeless(wanted),
                };
                (Kind::Arcane, ingredients, arcane.vis, AspectList::new())
            }
            GridRecipe::Infusion(infusion) => {
                let (kind, ingredients) = match &infusion.form {
                    InfusionForm::Shaped(pattern) => (Kind::Infusion, shaped(pattern)),
                    InfusionForm::Shapeless(wanted) => (Kind::Infusion, shapeless(wanted)),
                    InfusionForm::ShapelessWithTags { ingredients, .. } => {
                        (Kind::InfusionWithTags, shapeless(ingredients))
                    }
                };
                (kind, ingredients, infusion.vis, infusion.aspects.clone())
            }
        };
        Source {
            kind,
            output: recipe.output().item_id.clone(),
            count: recipe.output().count,
            ingredients,
            cost,
            aspects,
        }
    });
    crucible.chain(grid).collect()
}

fn inputs(wanted: &grid::Ingredient, items_of: &dyn Fn(&str) -> Vec<String>) -> Vec<Input> {
    let ids = match wanted.item.strip_prefix('#') {
        Some(tag) => items_of(tag),
        None => vec![wanted.item.clone()],
    };
    with_components(ids, &components(&wanted.tags))
}

/// The components a grid ingredient's tags stand for: the other way round than
/// `tc::recipes::book` makes them.
fn components(tags: &grid::Tags) -> Value {
    let mut components = Map::new();
    for (name, text) in tags {
        let value = serde_json::from_str(text).unwrap_or(Value::Null);
        let entry = name
            .strip_prefix(CUSTOM_DATA)
            .and_then(|rest| rest.strip_prefix('/'));
        let Some(entry) = entry else {
            components.insert(name.clone(), value);
            continue;
        };
        let data = components
            .entry(CUSTOM_DATA)
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(data) = data {
            data.insert(entry.to_owned(), value);
        }
    }
    if components.is_empty() {
        Value::Null
    } else {
        Value::Object(components)
    }
}

// Gear of other mods, which `bonus::gear` does not know: by the game's tags and
// numbers.

fn other_gear(host: &dyn Host, item: ItemKey, id: &str) -> Option<Gear> {
    let sum = |slot, attribute: &str| -> i32 {
        let modifiers = host.item_default_attribute_modifiers(item, slot);
        let modifiers = modifiers.unwrap_or_default();
        let added = modifiers.iter().filter(|m| {
            m.attribute.to_string() == attribute
                && m.modifier.operation == AttributeOperation::AddValue
        });
        added.map(|m| m.modifier.amount).sum::<f64>().round() as i32
    };
    let worn = [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
    ];
    let component = |name: &str| {
        let tag = host.item_default_component(item, name)?;
        Some(aspect_table::value(&tag))
    };
    let durability = component("minecraft:max_damage")?.as_i64()?;
    gear_by(&Numbers {
        in_tag: &|tag| GameFacts(host).in_tag(id, tag),
        armor: worn
            .into_iter()
            .map(|slot| sum(slot, "minecraft:armor"))
            .sum(),
        damage: sum(EquipmentSlot::MainHand, "minecraft:attack_damage"),
        durability: i32::try_from(durability).unwrap_or(i32::MAX),
        tool: component("minecraft:tool").unwrap_or_default(),
    })
}

/// An item that wears.
struct Numbers<'a> {
    in_tag: &'a dyn Fn(&str) -> bool,
    /// Armour points.
    armor: i32,
    /// What it adds to the hand's damage of 1.
    damage: i32,
    durability: i32,
    /// The component `minecraft:tool`.
    tool: Value,
}

fn gear_by(item: &Numbers<'_>) -> Option<Gear> {
    let is = |tags: &[&str]| tags.iter().any(|tag| (item.in_tag)(tag));
    if item.armor > 0 {
        Some(Gear::Armor(item.armor))
    } else if is(&["minecraft:swords"]) {
        Some(Gear::Sword(item.damage + 1))
    } else if is(&["c:tools/bow"]) {
        Some(Gear::Bow)
    } else if is(&["minecraft:pickaxes", "minecraft:axes", "minecraft:shovels"]) {
        Some(Gear::Tool(harvest_level(&item.tool, item.durability)))
    } else if is(&["minecraft:hoes", "c:tools/shear"]) {
        Some(Gear::HoeOrShears(item.durability))
    } else {
        None
    }
}

/// By the blocks the tool says it cannot harvest; for a mod's own tag of them by
/// the uses of wood, stone and iron.
fn harvest_level(tool: &Value, durability: i32) -> i32 {
    let rules = tool.get("rules").and_then(Value::as_array);
    let known = rules.into_iter().flatten().find_map(|rule| {
        let blocks = rule.get("blocks")?.as_str()?;
        let material = blocks
            .strip_prefix("#minecraft:incorrect_for_")?
            .strip_suffix("_tool")?;
        match material {
            "wooden" | "gold" => Some(0),
            "stone" | "copper" => Some(1),
            "iron" => Some(2),
            "diamond" => Some(3),
            "netherite" => Some(4),
            _ => None,
        }
    });
    known.unwrap_or(match durability {
        ..=59 => 0,
        60..=190 => 1,
        191..=250 => 2,
        _ => 3,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tc::aspects::aspect::Aspect::{self, *};

    struct NoGame;

    impl Game for NoGame {
        fn in_tag(&self, _: &str, _: &str) -> bool {
            false
        }

        fn container(&self, _: &str) -> Option<String> {
            None
        }
    }

    fn sources(recipes: &[Value]) -> Vec<Source> {
        let ids: Vec<String> = (0..recipes.len()).map(|n| format!("t:{n}")).collect();
        let (book, refused) = RecipeBook::load(ids.iter().map(String::as_str).zip(recipes));
        assert!(refused.is_empty(), "{refused:?}");
        from_book(&book, &|tag| {
            assert_eq!(tag, "t:logs");
            vec!["t:oak".into(), "t:birch".into()]
        })
    }

    fn list(entries: &[(Aspect, i32)]) -> AspectList {
        entries.iter().copied().collect()
    }

    #[test]
    fn a_crucible_recipe() {
        let found = sources(&[json!({ "type": "thaumrust_3:crucible", "order": 1,
            "research": "R", "vis": 5, "aspects": { "metal": 8, "magic": 4 },
            "result": { "id": "t:x", "count": 2 } })]);
        let expected = Source {
            kind: Kind::Crucible,
            output: "t:x".into(),
            count: 2,
            ingredients: vec![],
            cost: 5,
            aspects: list(&[(Metal, 8), (Magic, 4)]),
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_shaped_recipe_has_its_filled_cells_and_a_tags_items() {
        let found = sources(
            &[json!({ "type": "thaumrust_3:arcane", "order": 1, "vis": 20,
            "pattern": ["L L", " S "], "key": { "L": "#t:logs", "S": "t:stone" },
            "result": { "id": "t:x" } })],
        );
        let logs = vec![Input::from("t:oak"), Input::from("t:birch")];
        assert_eq!((found[0].kind, found[0].cost), (Kind::Arcane, 20));
        assert_eq!(
            found[0].ingredients,
            [logs.clone(), logs, vec![Input::from("t:stone")]]
        );
    }

    #[test]
    fn infusions_and_the_kind_that_tests_components() {
        let plain = json!({ "type": "thaumrust_3:infusion", "order": 1, "vis": 20,
            "aspects": { "motion": 12 }, "ingredients": ["t:a"], "result": { "id": "t:x" } });
        let mut testing = plain.clone();
        testing["order"] = json!(2);
        testing["with_components"] = json!({ "t:c": 1 });
        let found = sources(&[plain, testing]);
        let kinds: Vec<Kind> = found.iter().map(|source| source.kind).collect();
        assert_eq!(kinds, [Kind::Infusion, Kind::InfusionWithTags]);
        assert_eq!(found[0].aspects, list(&[(Motion, 12)]));
    }

    #[test]
    fn components_of_a_recipe_choose_the_entry() {
        let full = json!({ "minecraft:custom_data": { "aspect": "wind", "full": true } });
        let sources = sources(
            &[json!({ "type": "thaumrust_3:arcane", "order": 1, "vis": 0,
            "ingredients": [{ "item": "t:phial", "components": full }],
            "result": { "id": "t:x" } })],
        );
        let mut table = AspectTable::new();
        let rows = json!([
            { "item": "t:phial", "aspects": { "crystal": 1 } },
            { "item": "t:phial", "aspects": { "wind": 10 }, "components": full },
        ]);
        table.load(rows.to_string().as_bytes()).unwrap();
        let recipes = Recipes::new(sources);
        let found = ItemAspects::new(&table, &recipes, &NoGame).of(Item::plain("t:x"));
        assert_eq!(found, Some(list(&[(Wind, 8)])));
    }

    #[test]
    fn crafting_ingredients_keep_their_order() {
        let ingredient = Ingredient::of(vec!["t:b".into(), "t:a".into()]);
        let expected = [Input::from("t:b"), Input::from("t:a")];
        assert_eq!(taken(&ingredient, &Value::Null), expected);
    }

    #[test]
    fn components_a_crafting_recipe_asks_for() {
        let of = |items: Value, n: i32| json!({ "type": "neoforge:components", "items": items, "components": { "t:c": n } });
        let file = json!({ "key": { "A": of(json!("t:a"), 1), "B": of(json!(["t:b", "t:c"]), 2) },
            "result": { "id": "t:d", "components": { "t:c": 3 } } });
        let asked = |id: &str| asked_components(&file, &[id.to_owned()]);
        assert_eq!(asked("t:a"), Some(json!({ "t:c": 1 })));
        assert_eq!(asked("t:c"), Some(json!({ "t:c": 2 })));
        assert_eq!(asked("t:d"), None);
    }

    #[test]
    fn gear_of_other_mods() {
        let gear = |tag: &str, armor, damage, durability| {
            gear_by(&Numbers {
                in_tag: &|asked| asked == tag,
                armor,
                damage,
                durability,
                tool: Value::Null,
            })
        };
        assert_eq!(gear("", 6, 0, 240), Some(Gear::Armor(6)));
        // Iron's sword adds 5 to the hand's 1; the original's has 6.
        assert_eq!(gear("minecraft:swords", 0, 5, 250), Some(Gear::Sword(6)));
        assert_eq!(gear("c:tools/bow", 0, 0, 384), Some(Gear::Bow));
        assert_eq!(gear("minecraft:axes", 0, 8, 250), Some(Gear::Tool(2)));
        for tag in ["minecraft:hoes", "c:tools/shear"] {
            assert_eq!(gear(tag, 0, 0, 131), Some(Gear::HoeOrShears(131)));
        }
        assert_eq!(gear("", 0, 9, 100), None);
    }

    #[test]
    fn harvest_levels() {
        let tool = |material: &str| {
            json!({ "rules": [
                { "blocks": format!("#minecraft:incorrect_for_{material}_tool"),
                  "correct_for_drops": 0 },
                { "blocks": "#minecraft:mineable/pickaxe", "speed": 6.0 },
            ] })
        };
        for (material, level) in [
            ("wooden", 0),
            ("gold", 0),
            ("stone", 1),
            ("copper", 1),
            ("iron", 2),
            ("diamond", 3),
            ("netherite", 4),
        ] {
            assert_eq!(harvest_level(&tool(material), 1), level, "{material}");
        }
        for (durability, level) in [(59, 0), (131, 1), (250, 2), (1561, 3)] {
            assert_eq!(harvest_level(&tool("bronze"), durability), level);
            assert_eq!(harvest_level(&Value::Null, durability), level);
        }
    }
}
