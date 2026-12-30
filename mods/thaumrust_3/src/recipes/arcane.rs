//! Arcane recipes, made on the arcane worktable for vis.

use rekkit_core::inventory::ItemStack;

use super::grid::{CraftGrid, Ingredient, Pattern, is_unlocked, matches_shapeless};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArcaneForm {
    Shaped(Pattern),
    Shapeless(Vec<Ingredient>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArcaneRecipe {
    /// The research the player must have finished; empty for none.
    pub research: String,
    pub vis: u32,
    pub form: ArcaneForm,
    pub output: ItemStack,
}

impl ArcaneRecipe {
    /// Whether the grid makes this recipe for a player whose finished research
    /// `is_complete` knows.
    pub fn matches(&self, grid: &CraftGrid, is_complete: impl Fn(&str) -> bool) -> bool {
        is_unlocked(&self.research, is_complete)
            && match &self.form {
                ArcaneForm::Shaped(pattern) => pattern.matches(grid),
                ArcaneForm::Shapeless(ingredients) => matches_shapeless(ingredients, grid),
            }
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::{GridItem, test_grid::grid};
    use super::*;

    fn recipe(research: &str, form: ArcaneForm) -> ArcaneRecipe {
        ArcaneRecipe {
            research: research.into(),
            vis: 1,
            form,
            output: ItemStack::new("candle", 1),
        }
    }

    fn candle_grid(rows: [&str; 3]) -> CraftGrid {
        let symbols = [
            ('s', GridItem::new("string", 0)),
            ('t', GridItem::new("tallow", 0)),
        ];
        grid(rows, &symbols)
    }

    #[test]
    fn a_shaped_recipe_needs_its_layout_and_research() {
        let symbols = [
            ('S', Ingredient::new("string", 0)),
            ('T', Ingredient::new("tallow", 0)),
        ];
        let pattern = Pattern::new(&["S", "T", "T"], &symbols);
        let candle = recipe("TALLOW", ArcaneForm::Shaped(pattern));
        let done = |key: &str| key == "TALLOW";
        for rows in [
            ["s  ", "t  ", "t  "],
            [" s ", " t ", " t "],
            ["  s", "  t", "  t"],
        ] {
            assert!(candle.matches(&candle_grid(rows), done), "{rows:?}");
            assert!(!candle.matches(&candle_grid(rows), |_| false));
        }
        assert!(!candle.matches(&candle_grid(["t  ", "t  ", "s  "]), done));
        assert!(!candle.matches(&candle_grid(["s  ", "t  ", " t "]), done));
    }

    #[test]
    fn a_shapeless_recipe_needs_its_items_and_research() {
        let items = vec![Ingredient::new("tallow", 0), Ingredient::new("string", 0)];
        let form = ArcaneForm::Shapeless(items);
        let both = candle_grid(["  s", "   ", "t  "]);
        assert!(recipe("", form.clone()).matches(&both, |_| false));
        let locked = recipe("TALLOW", form);
        assert!(locked.matches(&both, |key| key == "TALLOW"));
        assert!(!locked.matches(&both, |key| key == "OTHER"));
        assert!(!locked.matches(&candle_grid(["  s", "   ", "   "]), |_| true));
    }
}
