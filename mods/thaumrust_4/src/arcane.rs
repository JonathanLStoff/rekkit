use crate::aspect::AspectList;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug)]
pub struct ResultStack {
    pub id: String,
    #[serde(default = "one")]
    pub count: i32,
}

fn one() -> i32 {
    1
}

#[derive(Deserialize, Clone, Debug)]
pub struct Recipe {
    #[serde(rename = "type")]
    pub kind: String,
    pub research: String,
    #[serde(default)]
    pub vis: BTreeMap<String, i32>,
    #[serde(default)]
    pub pattern: Vec<String>,
    #[serde(default)]
    pub key: BTreeMap<String, String>,
    #[serde(default)]
    pub ingredients: Vec<String>,
    pub result: ResultStack,
}

pub type Grid = [Option<String>; 9];

pub fn cost(recipe: &Recipe) -> AspectList {
    let mut list = AspectList::new();
    for (tag, amount) in &recipe.vis {
        list.add(tag, *amount);
    }
    list
}

pub fn find<'a>(
    list: &'a [Recipe],
    grid: &Grid,
    known: &dyn Fn(&str) -> bool,
    hit: &dyn Fn(&str, &str) -> bool,
) -> Option<&'a Recipe> {
    list.iter()
        .find(|recipe| known(&recipe.research) && matches(recipe, grid, hit))
}

fn matches(recipe: &Recipe, grid: &Grid, hit: &dyn Fn(&str, &str) -> bool) -> bool {
    match recipe.kind.rsplit(':').next() {
        Some("arcane_shaped") => shaped(recipe, grid, hit),
        Some("arcane_shapeless") => shapeless(recipe, grid, hit),
        _ => false,
    }
}

fn shaped(recipe: &Recipe, grid: &Grid, hit: &dyn Fn(&str, &str) -> bool) -> bool {
    let rows: Vec<Vec<char>> = recipe.pattern.iter().map(|r| r.chars().collect()).collect();
    let pw = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let ph = rows.len();
    let filled: Vec<(usize, usize)> = (0..9)
        .filter(|&i| grid[i].is_some())
        .map(|i| (i / 3, i % 3))
        .collect();
    if filled.is_empty() || pw == 0 || ph == 0 {
        return false;
    }
    let r0 = filled.iter().map(|p| p.0).min().unwrap_or(0);
    let c0 = filled.iter().map(|p| p.1).min().unwrap_or(0);
    let r1 = filled.iter().map(|p| p.0).max().unwrap_or(0);
    let c1 = filled.iter().map(|p| p.1).max().unwrap_or(0);
    if r1 - r0 + 1 != ph || c1 - c0 + 1 != pw {
        return false;
    }
    for pr in 0..ph {
        for pc in 0..pw {
            let want = rows[pr].get(pc).copied().unwrap_or(' ');
            let cell = &grid[(r0 + pr) * 3 + (c0 + pc)];
            let ok = match (want, cell) {
                (' ', None) => true,
                (' ', Some(_)) => false,
                (_, None) => false,
                (ch, Some(item)) => match recipe.key.get(&ch.to_string()) {
                    Some(ing) => hit(ing, item),
                    None => false,
                },
            };
            if !ok {
                return false;
            }
        }
    }
    true
}

fn shapeless(recipe: &Recipe, grid: &Grid, hit: &dyn Fn(&str, &str) -> bool) -> bool {
    let items: Vec<&str> = grid.iter().flatten().map(|s| s.as_str()).collect();
    if items.len() != recipe.ingredients.len() {
        return false;
    }
    let mut used = vec![false; items.len()];
    assign(&recipe.ingredients, 0, &items, &mut used, hit)
}

fn assign(
    wants: &[String],
    at: usize,
    items: &[&str],
    used: &mut [bool],
    hit: &dyn Fn(&str, &str) -> bool,
) -> bool {
    if at == wants.len() {
        return true;
    }
    for i in 0..items.len() {
        if !used[i] && hit(&wants[at], items[i]) {
            used[i] = true;
            if assign(wants, at + 1, items, used, hit) {
                return true;
            }
            used[i] = false;
        }
    }
    false
}

pub fn price(
    recipe: &Recipe,
    wand: &crate::wand::Wand,
    other_discount: crate::wand::Discount,
) -> AspectList {
    wand.price(&cost(recipe), other_discount)
}

pub fn affordable(
    recipe: &Recipe,
    wand: &crate::wand::Wand,
    other_discount: crate::wand::Discount,
) -> bool {
    wand.can_pay(&cost(recipe), other_discount)
}
