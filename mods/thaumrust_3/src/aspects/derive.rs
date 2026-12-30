//! Aspects derived from recipes (`ThaumcraftCraftingManager#generateTags`).
//!
//! [`ItemAspects`] looks an item up in the [`AspectTable`] and works out the
//! aspects of one without an entry from the [`Recipes`]. The kinds of recipe are
//! tried in the order of [`Kind`]; the first that gives something wins.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use super::aspect::Aspect;
use super::bonus::with_contents;
use super::list::AspectList;
use super::table::{AspectTable, Facts, Item, cull};

/// A search gives nothing for the item that makes it this many, nor for any
/// after it.
pub const SEARCH_LIMIT: usize = 100;

/// The part of an ingredient's aspects that is passed on.
const PASSED_ON: f32 = 0.8;

/// A share of an ingredient's aspect up to this is dropped.
const DROPPED: f32 = 0.5;

/// What makes the item, in the order they are tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Crucible,
    Arcane,
    Infusion,
    /// The infusion that tests NBT. The original fails on it, so it gives nothing.
    InfusionWithTags,
    /// By hand. Smelting is not a kind: leave those recipes out.
    Crafting,
}

/// An item a recipe takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub id: String,
    /// Its components by id, as a JSON object; null for none.
    pub components: Value,
}

impl From<&str> for Input {
    fn from(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            components: Value::Null,
        }
    }
}

/// A recipe, as far as aspects go.
#[derive(Debug, Clone, PartialEq)]
pub struct Recipe {
    pub kind: Kind,
    pub output: String,
    pub count: u32,
    /// One for each filled cell, with the items it takes: a tag's in their order.
    pub ingredients: Vec<Vec<Input>>,
    /// The vis it costs; 0 for crafting.
    pub cost: u32,
    /// The aspects a crucible or infusion recipe asks for.
    pub aspects: AspectList,
}

impl Recipe {
    /// For how many items its amounts are.
    fn made(&self) -> u32 {
        self.count.max(1)
    }
}

/// All recipes by what they make, and the results worked out so far. New recipes
/// or table entries need a new one.
#[derive(Debug, Default)]
pub struct Recipes {
    by_output: HashMap<String, Vec<Recipe>>,
    remembered: Mutex<HashMap<String, AspectList>>,
}

impl Recipes {
    /// The order counts between recipes of one kind for the same item.
    pub fn new(recipes: impl IntoIterator<Item = Recipe>) -> Self {
        let mut by_output: HashMap<String, Vec<Recipe>> = HashMap::new();
        for recipe in recipes {
            by_output
                .entry(recipe.output.clone())
                .or_default()
                .push(recipe);
        }
        Self {
            by_output,
            remembered: Mutex::default(),
        }
    }

    fn of(&self, id: &str, kind: Kind) -> impl Iterator<Item = &Recipe> {
        let all = self.by_output.get(id).into_iter().flatten();
        all.filter(move |recipe| recipe.kind == kind)
    }

    fn remembered(&self) -> MutexGuard<'_, HashMap<String, AspectList>> {
        self.remembered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the look-up has to ask the game.
pub trait Game {
    fn in_tag(&self, item: &str, tag: &str) -> bool;

    /// The item that stays behind when this one is used up: a milk bucket's
    /// bucket.
    fn container(&self, item: &str) -> Option<String>;
}

/// The items one look-up has come across.
#[derive(Debug, Default)]
struct Search {
    /// Being worked on now, each for the one before it.
    open: Vec<String>,
    /// All of them, `history` in the original.
    seen: HashSet<String>,
}

/// The aspects of items, from the table and the recipes.
pub struct ItemAspects<'a> {
    table: &'a AspectTable,
    recipes: &'a Recipes,
    game: &'a dyn Game,
    search: RefCell<Search>,
}

impl<'a> ItemAspects<'a> {
    pub fn new(table: &'a AspectTable, recipes: &'a Recipes, game: &'a dyn Game) -> Self {
        Self {
            table,
            recipes,
            game,
            search: RefCell::default(),
        }
    }

    /// The aspects of one of the item, None if it has none (`getObjectTags`).
    /// A potion's effects and a filled jar's essentia are in it, for an
    /// ingredient too; what gear and enchantments add is not.
    pub fn of(&self, item: Item<'_>) -> Option<AspectList> {
        with_contents(self.table.aspects_of(item, self), item)
    }

    /// `generateTagsFromRecipes`.
    fn by_recipes(&self, id: &str) -> Option<AspectList> {
        if let Some(recipe) = self.recipes.of(id, Kind::Crucible).next() {
            return Some(by_crucible(recipe));
        }
        self.by_vis_recipes(id, Kind::Arcane)
            .or_else(|| self.by_vis_recipes(id, Kind::Infusion))
            .or_else(|| self.by_crafting(id))
    }

    /// Arcane and infusion: the largest sum, the last on a tie.
    fn by_vis_recipes(&self, id: &str, kind: Kind) -> Option<AspectList> {
        let (_, recipe, mut list) = self
            .recipes
            .of(id, kind)
            .map(|recipe| {
                let (sum, list) = self.by_ingredients(recipe);
                (sum, recipe, list)
            })
            .max_by_key(|&(sum, ..)| sum)?;
        let made = recipe.made() as f32;
        list.add(Aspect::Magic, round(recipe.cost as f32 / 10.0 / made));
        if kind == Kind::Infusion {
            for (aspect, amount) in recipe.aspects.iter() {
                list.add(aspect, round(amount as f32 / made));
            }
        }
        Some(list)
    }

    /// Crafting: the smallest sum above 0, the first on a tie.
    fn by_crafting(&self, id: &str) -> Option<AspectList> {
        self.recipes
            .of(id, Kind::Crafting)
            .map(|recipe| self.by_ingredients(recipe))
            .filter(|&(sum, _)| sum > 0)
            .min_by_key(|&(sum, _)| sum)
            .map(|(_, list)| list)
    }

    /// What the ingredients pass on, and the sum of it.
    fn by_ingredients(&self, recipe: &Recipe) -> (i32, AspectList) {
        // The same item in several cells is rounded once, for all of them.
        let mut inputs: Vec<(&Input, u32)> = Vec::new();
        for cell in &recipe.ingredients {
            let input = match cell.as_slice() {
                [only] => Some(only),
                several => several.iter().find(|input| self.of_input(input).is_some()),
            };
            let Some(input) = input else { continue };
            match inputs.iter_mut().find(|(known, _)| *known == input) {
                Some((_, number)) => *number += 1,
                None => inputs.push((input, 1)),
            }
        }

        let mut list = AspectList::new();
        let mut sum = 0;
        for (input, number) in inputs {
            let aspects = self.of_input(input).unwrap_or_default();
            let kept = self
                .game
                .container(&input.id)
                .and_then(|id| self.of_input(&Input::from(id.as_str())))
                .unwrap_or_default();
            for (aspect, amount) in aspects.iter().filter(|&(a, _)| kept.amount(a) <= 0) {
                let share = amount as f32 * number as f32 / recipe.made() as f32;
                if share > DROPPED {
                    let passed = round(share * PASSED_ON).max(1);
                    list.add(aspect, passed);
                    sum += passed;
                }
            }
        }
        (sum, list)
    }

    /// The aspects of an ingredient or a container.
    fn of_input(&self, input: &Input) -> Option<AspectList> {
        let item = Item {
            id: &input.id,
            components: &input.components,
        };
        // The table would give a complex entry without its recipes' part here,
        // where the original has no entry yet.
        if input.components.is_null() && self.search.borrow().open.contains(&input.id) {
            return with_contents(None, item);
        }
        self.of(item)
    }
}

impl Facts for ItemAspects<'_> {
    fn in_tag(&self, item: &str, tag: &str) -> bool {
        self.game.in_tag(item, tag)
    }

    /// `generateTags` for an item without an entry. As in the original only a
    /// result is remembered: an item that gave nothing, perhaps because of where
    /// the search began, is worked out again the next time.
    fn derived(&self, item: Item<'_>) -> Option<AspectList> {
        if let Some(list) = self.recipes.remembered().get(item.id) {
            return Some(list.clone());
        }
        {
            let mut search = self.search.borrow_mut();
            if !search.seen.insert(item.id.to_owned()) || search.seen.len() >= SEARCH_LIMIT {
                return None;
            }
            search.open.push(item.id.to_owned());
        }
        let found = self.by_recipes(item.id).map(cull);
        {
            let mut search = self.search.borrow_mut();
            search.open.pop();
            if search.open.is_empty() {
                search.seen.clear();
            }
        }
        if let Some(list) = &found {
            self.recipes
                .remembered()
                .insert(item.id.to_owned(), list.clone());
        }
        found
    }
}

/// `generateTagsFromCrucibleRecipes`: what the recipe asks for, by whole division.
fn by_crucible(recipe: &Recipe) -> AspectList {
    let mut list = AspectList::new();
    list.add(Aspect::Magic, round(recipe.cost as f32 / 10.0));
    let made = i32::try_from(recipe.made()).unwrap_or(i32::MAX);
    for (aspect, amount) in recipe.aspects.iter() {
        list.add(aspect, amount / made);
    }
    list
}

/// `Math.round`: a half goes up.
fn round(value: f32) -> i32 {
    (value + 0.5).floor() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use Aspect::*;
    use serde_json::json;
    use std::cell::Cell;

    /// `t:full_x` leaves `t:x` behind; `t:x_log` is in the tag `t:logs`.
    #[derive(Default)]
    struct TestGame {
        containers_asked: Cell<u32>,
    }

    impl Game for TestGame {
        fn in_tag(&self, item: &str, tag: &str) -> bool {
            tag == "t:logs" && item.ends_with("_log")
        }

        fn container(&self, item: &str) -> Option<String> {
            self.containers_asked.set(self.containers_asked.get() + 1);
            item.strip_prefix("t:full_").map(|rest| format!("t:{rest}"))
        }
    }

    fn list(entries: &[(Aspect, i32)]) -> AspectList {
        entries.iter().copied().collect()
    }

    fn table(entries: &[(&str, &[(Aspect, i32)])]) -> AspectTable {
        let rows: Vec<Value> = entries
            .iter()
            .map(|(id, aspects)| {
                let aspects: serde_json::Map<_, _> = aspects
                    .iter()
                    .map(|(a, n)| (a.key().to_owned(), json!(n)))
                    .collect();
                json!({ "item": id, "aspects": aspects })
            })
            .collect();
        let mut table = AspectTable::new();
        table.load(json!(rows).to_string().as_bytes()).unwrap();
        table
    }

    /// Each ingredient is an id, or several with `|` between them.
    fn recipe(kind: Kind, output: &str, count: u32, ingredients: &[&str]) -> Recipe {
        Recipe {
            kind,
            output: output.to_owned(),
            count,
            ingredients: ingredients
                .iter()
                .map(|cell| cell.split('|').map(Input::from).collect())
                .collect(),
            cost: 0,
            aspects: AspectList::new(),
        }
    }

    fn crafting(output: &str, count: u32, ingredients: &[&str]) -> Recipe {
        recipe(Kind::Crafting, output, count, ingredients)
    }

    fn with(mut recipe: Recipe, cost: u32, aspects: &[(Aspect, i32)]) -> Recipe {
        recipe.cost = cost;
        recipe.aspects = list(aspects);
        recipe
    }

    fn look_up(table: &AspectTable, recipes: &Recipes, id: &str) -> Option<AspectList> {
        ItemAspects::new(table, recipes, &TestGame::default()).of(Item::plain(id))
    }

    fn one(table: &AspectTable, recipes: impl IntoIterator<Item = Recipe>) -> Option<AspectList> {
        look_up(table, &Recipes::new(recipes), "t:x")
    }

    #[test]
    fn own_entry_goes_before_recipes() {
        let t = table(&[("t:x", &[(Rock, 1)]), ("t:a", &[(Wood, 8)])]);
        assert_eq!(
            one(&t, [crafting("t:x", 1, &["t:a"])]),
            Some(list(&[(Rock, 1)]))
        );
        assert_eq!(one(&table(&[]), []), None);
    }

    #[test]
    fn kinds_are_tried_in_order() {
        let t = table(&[("t:a", &[(Wood, 10)])]);
        let mut recipes = vec![
            crafting("t:x", 1, &["t:a"]),
            with(
                recipe(Kind::Infusion, "t:x", 1, &["t:a"]),
                20,
                &[(Motion, 3)],
            ),
            with(recipe(Kind::Arcane, "t:x", 1, &["t:a"]), 30, &[]),
            with(recipe(Kind::Crucible, "t:x", 1, &[]), 40, &[(Metal, 5)]),
        ];
        let expected = [
            list(&[(Magic, 4), (Metal, 5)]),
            list(&[(Magic, 3), (Wood, 8)]),
            list(&[(Magic, 2), (Motion, 3), (Wood, 8)]),
            list(&[(Wood, 8)]),
        ];
        for want in expected {
            assert_eq!(one(&t, recipes.clone()), Some(want));
            recipes.pop();
        }
    }

    #[test]
    fn crucible_divides_whole_and_takes_the_first_recipe() {
        let first = with(
            recipe(Kind::Crucible, "t:x", 3, &[]),
            25,
            &[(Metal, 8), (Wood, 2)],
        );
        let second = with(recipe(Kind::Crucible, "t:x", 1, &[]), 500, &[(Fire, 50)]);
        // The cost is not shared out: 2.5 is 3. Wood is 2 / 3, nothing.
        assert_eq!(
            one(&table(&[]), [first, second]),
            Some(list(&[(Magic, 3), (Metal, 2)]))
        );
    }

    #[test]
    fn arcane_cost_is_shared_out() {
        let t = table(&[("t:a", &[(Rock, 4)])]);
        let made = |cost, count| {
            let arcane = with(recipe(Kind::Arcane, "t:x", count, &["t:a"]), cost, &[]);
            one(&t, [arcane]).unwrap().amount(Magic)
        };
        assert_eq!(
            (made(30, 2), made(28, 2), made(5, 1), made(4, 1)),
            (2, 1, 1, 0)
        );
    }

    #[test]
    fn arcane_and_infusion_take_the_largest_sum_and_the_last_on_a_tie() {
        let t = table(&[
            ("t:small", &[(Rock, 2)]),
            ("t:big", &[(Wood, 10)]),
            ("t:tie", &[(Metal, 10)]),
        ]);
        for kind in [Kind::Arcane, Kind::Infusion] {
            let of = |input| recipe(kind, "t:x", 1, &[input]);
            // The cost does not count in the sum.
            let small = with(of("t:small"), 900, &[]);
            let found = one(&t, [of("t:big"), of("t:tie"), small.clone()]);
            assert_eq!(found, Some(list(&[(Metal, 8)])));
            let found = one(&t, [small, of("t:tie"), of("t:big")]);
            assert_eq!(found, Some(list(&[(Wood, 8)])));
        }
    }

    #[test]
    fn infusion_rounds_its_own_aspects() {
        let t = table(&[("t:a", &[(Motion, 10)])]);
        let infusion = with(
            recipe(Kind::Infusion, "t:x", 2, &["t:a"]),
            40,
            &[(Motion, 3), (Fire, 4), (Magic, 1)],
        );
        // Motion 4 of the ingredient and 1.5; Magic 2 of the cost and 0.5.
        assert_eq!(
            one(&t, [infusion]),
            Some(list(&[(Motion, 6), (Fire, 2), (Magic, 3)]))
        );
    }

    #[test]
    fn infusion_that_tests_nbt_gives_nothing() {
        let t = table(&[("t:a", &[(Wood, 10)])]);
        let nbt = with(
            recipe(Kind::InfusionWithTags, "t:x", 1, &["t:a"]),
            90,
            &[(Fire, 9)],
        );
        assert_eq!(one(&t, [nbt.clone()]), None);
        assert_eq!(
            one(&t, [nbt, crafting("t:x", 1, &["t:a"])]),
            Some(list(&[(Wood, 8)]))
        );
    }

    #[test]
    fn vis_recipe_without_any_aspects_still_wins() {
        let t = table(&[("t:a", &[(Wood, 10)])]);
        let arcane = with(recipe(Kind::Arcane, "t:x", 1, &["t:none"]), 4, &[]);
        assert_eq!(one(&t, [arcane, crafting("t:x", 1, &["t:a"])]), None);
    }

    #[test]
    fn crafting_takes_the_smallest_sum_above_0_and_the_first_on_a_tie() {
        let t = table(&[
            ("t:big", &[(Rock, 20)]),
            ("t:a", &[(Wood, 5)]),
            ("t:b", &[(Metal, 5)]),
        ]);
        let of = |input| crafting("t:x", 1, &[input]);
        let found = one(&t, [of("t:big"), of("t:none"), of("t:a"), of("t:b")]);
        assert_eq!(found, Some(list(&[(Wood, 4)])));
        assert_eq!(one(&t, [of("t:none")]), None);
    }

    #[test]
    fn shares_are_rounded_and_dropped_at_a_half() {
        let of = |amount, number, count| {
            let t = table(&[("t:a", &[(Wood, amount)])]);
            one(&t, [crafting("t:x", count, &vec!["t:a"; number])])
                .map_or(0, |found| found.amount(Wood))
        };
        // 0.5 is dropped; just above it is 1 at least.
        assert_eq!((of(1, 1, 2), of(2, 1, 4), of(4, 1, 7)), (0, 0, 1));
        // A log's 4 over 4 planks; two planks over 4 sticks.
        assert_eq!((of(4, 1, 4), of(1, 2, 4)), (1, 0));
        // 0.8 of 3 is 2.4, of 2 is 1.6, of 4.5 is 3.6.
        assert_eq!((of(3, 1, 1), of(2, 1, 1), of(9, 1, 2)), (2, 2, 4));
        // The same item in three cells is rounded once: 0.8 of 9, not 3 times 2.
        assert_eq!(of(3, 3, 1), 7);
    }

    #[test]
    fn different_ingredients_are_rounded_apart_and_added() {
        let t = table(&[("t:a", &[(Wood, 3), (Fire, 1)]), ("t:b", &[(Wood, 3)])]);
        assert_eq!(
            one(&t, [crafting("t:x", 1, &["t:a", "t:b", "t:none"])]),
            Some(list(&[(Wood, 4), (Fire, 1)]))
        );
    }

    #[test]
    fn a_tag_gives_its_first_item_with_aspects() {
        let t = table(&[("t:a", &[(Wood, 5)]), ("t:b", &[(Metal, 1)])]);
        assert_eq!(
            one(&t, [crafting("t:x", 1, &["t:none|t:a|t:b"])]),
            Some(list(&[(Wood, 4)]))
        );
        assert_eq!(one(&t, [crafting("t:x", 1, &["t:none|t:no"])]), None);
        // The item a tag gives counts with the same item in another cell.
        assert_eq!(
            one(&t, [crafting("t:x", 3, &["t:none|t:a", "t:a", "t:a"])]),
            Some(list(&[(Wood, 4)]))
        );
    }

    #[test]
    fn aspects_of_the_container_are_left_out() {
        let t = table(&[
            ("t:full_bucket", &[(Metal, 20), (Life, 5)]),
            ("t:bucket", &[(Metal, 13)]),
            ("t:full_cup", &[(Water, 5)]),
        ]);
        assert_eq!(
            one(&t, [crafting("t:x", 1, &["t:full_bucket"])]),
            Some(list(&[(Life, 4)]))
        );
        // A container without aspects takes nothing away.
        assert_eq!(
            one(&t, [crafting("t:x", 1, &["t:full_cup"])]),
            Some(list(&[(Water, 4)]))
        );
    }

    #[test]
    fn container_can_come_from_recipes_too() {
        let t = table(&[
            ("t:full_bucket", &[(Metal, 20), (Life, 5)]),
            ("t:iron", &[(Metal, 4)]),
        ]);
        let recipes = [
            crafting("t:x", 1, &["t:full_bucket"]),
            crafting("t:bucket", 1, &["t:iron"; 3]),
        ];
        assert_eq!(one(&t, recipes), Some(list(&[(Life, 4)])));
    }

    #[test]
    fn ingredients_are_worked_out_from_their_recipes() {
        let t = table(&[("t:log", &[(Wood, 16)])]);
        let recipes = [
            crafting("t:plank", 1, &["t:log"]),
            crafting("t:x", 1, &["t:plank"]),
        ];
        // 0.8 of 16 is 13, 0.8 of 13 is 10.
        assert_eq!(one(&t, recipes), Some(list(&[(Wood, 10)])));
    }

    #[test]
    fn a_loop_ends_and_gives_nothing() {
        let recipes = Recipes::new([
            crafting("t:x", 9, &["t:block"]),
            crafting("t:block", 1, &["t:x"; 9]),
            crafting("t:self", 1, &["t:self"]),
        ]);
        let t = table(&[]);
        let game = TestGame::default();
        let aspects = ItemAspects::new(&t, &recipes, &game);
        for id in ["t:x", "t:block", "t:self", "t:x"] {
            assert_eq!(aspects.of(Item::plain(id)), None, "{id}");
        }
        assert!(aspects.search.borrow().seen.is_empty());
    }

    #[test]
    fn a_loop_with_another_recipe_in_it_gives_that() {
        let t = table(&[("t:sap", &[(Wood, 10)])]);
        let recipes = Recipes::new([
            crafting("t:x", 9, &["t:block"]),
            crafting("t:x", 1, &["t:sap"]),
            crafting("t:block", 1, &["t:x"; 9]),
        ]);
        assert_eq!(look_up(&t, &recipes, "t:x"), Some(list(&[(Wood, 8)])));
        // 0.8 of 72 is 57.6.
        assert_eq!(look_up(&t, &recipes, "t:block"), Some(list(&[(Wood, 58)])));
    }

    /// `t:0` is made of `t:1` and so on; the last is made of `t:end`.
    fn chain(length: usize) -> Recipes {
        Recipes::new((0..length).map(|n| {
            let from = if n + 1 == length {
                "t:end".to_owned()
            } else {
                format!("t:{}", n + 1)
            };
            crafting(&format!("t:{n}"), 1, &[&from])
        }))
    }

    #[test]
    fn the_search_stops_at_100_items() {
        let t = table(&[("t:end", &[(Wood, 1)])]);
        let wood = Some(list(&[(Wood, 1)]));
        assert_eq!(look_up(&t, &chain(SEARCH_LIMIT - 1), "t:0"), wood);
        let recipes = chain(SEARCH_LIMIT);
        assert_eq!(look_up(&t, &recipes, "t:0"), None);
        // Nothing is remembered as nothing: from nearer the end it works, and
        // then from the start as well.
        assert_eq!(look_up(&t, &recipes, "t:50"), wood);
        assert_eq!(look_up(&t, &recipes, "t:0"), wood);
    }

    fn swiftness() -> Input {
        Input {
            id: "minecraft:potion".into(),
            components: json!({ "minecraft:potion_contents": { "potion": "minecraft:swiftness" } }),
        }
    }

    #[test]
    fn a_potion_ingredient_passes_on_its_effects() {
        let t = table(&[("minecraft:potion", &[(Crystal, 5)])]);
        let mut made = crafting("t:x", 1, &[]);
        made.ingredients = vec![vec![swiftness()]];
        // 0.8 of 5, 1, 2 and 3; at least 1.
        let passed = list(&[(Crystal, 4), (Water, 1), (Magic, 2), (Motion, 2)]);
        assert_eq!(one(&t, [made]), Some(passed));
    }

    #[test]
    fn a_potions_effects_are_not_remembered_for_the_next() {
        let t = table(&[("t:a", &[(Crystal, 5)])]);
        let recipes = Recipes::new([crafting("minecraft:potion", 1, &["t:a"])]);
        let game = TestGame::default();
        let aspects = ItemAspects::new(&t, &recipes, &game);
        let potion = swiftness();
        let full = aspects.of(Item {
            id: &potion.id,
            components: &potion.components,
        });
        let all = list(&[(Crystal, 4), (Water, 1), (Magic, 2), (Motion, 3)]);
        assert_eq!(full, Some(all));
        let plain = aspects.of(Item::plain("minecraft:potion"));
        assert_eq!(plain, Some(list(&[(Crystal, 4), (Water, 1)])));
    }

    #[test]
    fn results_are_remembered() {
        let t = table(&[("t:a", &[(Wood, 10)])]);
        let recipes = Recipes::new([
            crafting("t:x", 1, &["t:mid"]),
            crafting("t:mid", 1, &["t:a"]),
        ]);
        let game = TestGame::default();
        let first = ItemAspects::new(&t, &recipes, &game).of(Item::plain("t:x"));
        assert_eq!(first, Some(list(&[(Wood, 6)])));
        let asked = game.containers_asked.get();
        assert_eq!(asked, 2);
        // Another look-up works nothing out, for the ingredient neither.
        let again = ItemAspects::new(&t, &recipes, &game);
        assert_eq!(again.of(Item::plain("t:x")), first);
        assert_eq!(again.of(Item::plain("t:mid")), Some(list(&[(Wood, 8)])));
        assert_eq!(game.containers_asked.get(), asked);
    }

    #[test]
    fn at_most_five_aspects_are_kept() {
        let t = table(&[
            ("t:a", &[(Wood, 10), (Rock, 20), (Fire, 30)]),
            ("t:b", &[(Water, 40), (Metal, 50), (Life, 5)]),
        ]);
        assert_eq!(
            one(&t, [crafting("t:x", 1, &["t:a", "t:b"])]),
            Some(list(&[
                (Wood, 8),
                (Rock, 16),
                (Fire, 24),
                (Water, 32),
                (Metal, 40)
            ]))
        );
    }

    #[test]
    fn complex_entries_and_tags_work_with_recipes() {
        let mut t = AspectTable::new();
        let rows = json!([
            { "tag": "t:logs", "aspects": { Wood.key(): 10 } },
            { "item": "t:x", "complex": true, "aspects": { Magic.key(): 2 } },
        ]);
        t.load(rows.to_string().as_bytes()).unwrap();
        let recipes = Recipes::new([
            crafting("t:x", 1, &["t:oak_log"]),
            crafting("t:x", 1, &["t:y"]),
            crafting("t:y", 1, &["t:x"]),
        ]);
        // `t:x` in its own search gives nothing, not its Magic alone.
        let x = Some(list(&[(Magic, 2), (Wood, 8)]));
        assert_eq!(look_up(&t, &recipes, "t:x"), x);
        assert_eq!(
            look_up(&t, &recipes, "t:y"),
            Some(list(&[(Magic, 2), (Wood, 6)]))
        );
    }

    #[test]
    fn components_of_an_ingredient_choose_its_entry() {
        let mut t = AspectTable::new();
        let rows = json!([{ "item": "t:potion", "components": { "t:kind": "water" },
            "aspects": { Water.key(): 5 } }]);
        t.load(rows.to_string().as_bytes()).unwrap();
        let mut brewed = crafting("t:x", 1, &["t:potion"]);
        assert_eq!(one(&t, [brewed.clone()]), None);
        brewed.ingredients[0][0].components = json!({ "t:kind": "water" });
        assert_eq!(one(&t, [brewed]), Some(list(&[(Water, 4)])));
    }
}
