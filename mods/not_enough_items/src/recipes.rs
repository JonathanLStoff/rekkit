//! Recipes by what they make and by what they use, and the places of their slots in each view.
//! Plain data: the glue reads the client's recipes into this model and draws it.

use std::collections::HashMap;

/// The recipe type a fuel entry is listed under (NEI's "Fuel" handler).
pub const FUEL_KIND: &str = "not_enough_items:fuel";
/// Recipes per page: `TemplateRecipeHandler.recipiesPerPage` returns 2.
pub const PER_PAGE: usize = 2;
/// Height of one recipe on a page: `GuiRecipe` puts each 65 px down.
pub const BLOCK_H: f32 = 65.0;

/// The view a recipe is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// A grid of ingredients to the right-hand result (crafting, and any other type).
    Grid,
    /// One input, an arrow and the result (`FurnaceRecipeHandler`).
    Cooking,
    /// One fuel item (`FuelRecipeHandler`).
    Fuel,
    /// Ingredient, potion before and blaze powder on the left, potion after on the right (`BrewingRecipeHandler`).
    Brewing,
}

impl Layout {
    /// The view for a recipe type id.
    pub fn of(kind: &str) -> Self {
        match kind {
            "minecraft:smelting"
            | "minecraft:blasting"
            | "minecraft:smoking"
            | "minecraft:campfire_cooking" => Self::Cooking,
            FUEL_KIND => Self::Fuel,
            crate::brewing::KIND => Self::Brewing,
            _ => Self::Grid,
        }
    }
}

/// One slot: the item ids it takes. More than one is an alternative that takes turns in the view;
/// none is an empty cell of a shaped grid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub items: Vec<String>,
    /// The potion id a potion slot takes (`minecraft:potion` with this `potion_contents`); None for any stack.
    pub potion: Option<String>,
}

/// A recipe as the views show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    /// The recipe's id, for the overlay (empty for a fuel entry).
    pub id: String,
    /// The recipe type id (`minecraft:crafting_shaped`), its tab.
    pub kind: String,
    /// Columns of the ingredient grid (row-major `slots`); 1 for a single-slot view.
    pub width: usize,
    /// The ingredients, row-major, empty cells included.
    pub slots: Vec<Slot>,
    /// The item id and count it makes; None for a fuel entry.
    pub result: Option<(String, u32)>,
    /// The potion id the result carries, if any.
    pub result_potion: Option<String>,
    /// Ticks a cooking recipe takes, or a fuel's burn time.
    pub time: Option<u32>,
    /// Experience a cooking recipe gives.
    pub experience: Option<f32>,
}

impl Recipe {
    /// The fuel entry for `item`, which burns for `ticks`.
    pub fn fuel(item: &str, ticks: u32) -> Self {
        Self {
            id: String::new(),
            kind: FUEL_KIND.into(),
            width: 1,
            slots: vec![Slot {
                items: vec![item.into()],
                potion: None,
            }],
            result: None,
            result_potion: None,
            time: Some(ticks),
            experience: None,
        }
    }

    pub fn layout(&self) -> Layout {
        Layout::of(&self.kind)
    }
}

/// The index key of an item, with its potion id when it has one (a potion is one item with a component).
pub fn key(item: &str, potion: Option<&str>) -> String {
    match potion {
        Some(potion) => format!("{item}|{potion}"),
        None => item.to_string(),
    }
}

/// Recipes by result and by ingredient, indexes into `recipes`.
#[derive(Debug, Default)]
pub struct Index {
    pub recipes: Vec<Recipe>,
    by_result: HashMap<String, Vec<usize>>,
    by_ingredient: HashMap<String, Vec<usize>>,
}

impl Index {
    pub fn new(recipes: Vec<Recipe>) -> Self {
        let mut index = Self {
            recipes,
            ..Self::default()
        };
        for (i, recipe) in index.recipes.iter().enumerate() {
            if let Some((item, _)) = &recipe.result {
                let k = key(item, recipe.result_potion.as_deref());
                index.by_result.entry(k).or_default().push(i);
            }
            for slot in &recipe.slots {
                for item in &slot.items {
                    let list = index
                        .by_ingredient
                        .entry(key(item, slot.potion.as_deref()))
                        .or_default();
                    if list.last() != Some(&i) {
                        list.push(i);
                    }
                }
            }
            let fuel = recipe.slots.first().and_then(|s| s.items.first());
            if let (true, Some(item)) = (recipe.kind == FUEL_KIND, fuel) {
                index.by_result.entry(item.clone()).or_default().push(i);
            }
        }
        index
    }

    /// Recipes that make `item`, in the order they were read.
    pub fn making(&self, item: &str) -> &[usize] {
        self.by_result.get(item).map_or(&[], Vec::as_slice)
    }

    /// Recipes that take `item` as an ingredient.
    pub fn using(&self, item: &str) -> &[usize] {
        self.by_ingredient.get(item).map_or(&[], Vec::as_slice)
    }
}

/// The recipes of `indices` grouped by type: one tab each, in first-seen order.
pub fn tabs(recipes: &[Recipe], indices: &[usize]) -> Vec<(String, Vec<usize>)> {
    let mut tabs: Vec<(String, Vec<usize>)> = Vec::new();
    for &i in indices {
        let kind = &recipes[i].kind;
        match tabs.iter_mut().find(|(k, _)| k == kind) {
            Some((_, list)) => list.push(i),
            None => tabs.push((kind.clone(), vec![i])),
        }
    }
    tabs
}

/// Pages of `count` recipes; an empty list still has one page to show.
pub fn pages(count: usize) -> usize {
    count.div_ceil(PER_PAGE).max(1)
}

/// Where the slot `index` of a recipe sits in its block, from the block's top left (GUI pixels).
pub fn slot_place(layout: Layout, index: usize, width: usize) -> [f32; 2] {
    match layout {
        Layout::Grid => {
            let (col, row) = (index % width.max(1), index / width.max(1));
            [25.0 + 18.0 * col as f32, 6.0 + 18.0 * row as f32]
        }
        Layout::Cooking => [51.0, 6.0],
        Layout::Fuel => [51.0, 42.0],
        Layout::Brewing => [[51.0, 6.0], [29.0, 42.0], [7.0, 42.0]][index.min(2)],
    }
}

/// Where the result sits in its block.
pub fn result_place(layout: Layout) -> [f32; 2] {
    match layout {
        Layout::Grid => [119.0, 24.0],
        Layout::Cooking | Layout::Fuel | Layout::Brewing => [111.0, 24.0],
    }
}

/// The arrow between input and result, `[x, y, w, h]`; none for a grid or a fuel.
pub fn arrow(layout: Layout) -> Option<[f32; 4]> {
    matches!(layout, Layout::Cooking | Layout::Brewing).then_some([74.0, 23.0, 24.0, 16.0])
}
