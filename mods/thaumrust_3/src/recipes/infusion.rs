//! Infusion recipes, made on the infusion altar for vis and aspects.

use rekkit_core::inventory::ItemStack;

use super::grid::{
    CraftGrid, Ingredient, Pattern, is_unlocked, matches_shapeless, matches_shapeless_with_tags,
};
use crate::aspects::list::AspectList;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InfusionForm {
    Shaped(Pattern),
    Shapeless(Vec<Ingredient>),
    /// Shapeless, with one of `tags` (name and value) on every input.
    ShapelessWithTags {
        ingredients: Vec<Ingredient>,
        tags: Vec<(String, String)>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfusionRecipe {
    /// The research the player must have finished; empty for none.
    pub research: String,
    pub vis: u32,
    /// What the altar takes from the jars around it.
    pub aspects: AspectList,
    pub form: InfusionForm,
    pub output: ItemStack,
}

impl InfusionRecipe {
    /// Whether the grid makes this recipe for a player whose finished research
    /// `is_complete` knows. Its [`aspects`](Self::aspects) are not checked here.
    pub fn matches(&self, grid: &CraftGrid, is_complete: impl Fn(&str) -> bool) -> bool {
        is_unlocked(&self.research, is_complete)
            && match &self.form {
                InfusionForm::Shaped(pattern) => pattern.matches(grid),
                InfusionForm::Shapeless(ingredients) => matches_shapeless(ingredients, grid),
                InfusionForm::ShapelessWithTags { ingredients, tags } => {
                    matches_shapeless_with_tags(ingredients, tags, grid)
                }
            }
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::{GridItem, test_grid::grid};
    use super::*;

    fn recipe(form: InfusionForm) -> InfusionRecipe {
        InfusionRecipe {
            research: "MIRROR".into(),
            vis: 20,
            aspects: AspectList::new(),
            form,
            output: ItemStack::new("hand_mirror", 1),
        }
    }

    fn done(key: &str) -> bool {
        key == "MIRROR"
    }

    fn mirror_grid(rows: [&str; 3]) -> CraftGrid {
        let symbols = [
            ('m', GridItem::new("mirror", 0)),
            ('w', GridItem::new("wand", 7)),
        ];
        grid(rows, &symbols)
    }

    fn items() -> [Ingredient; 2] {
        [Ingredient::new("mirror", 0), Ingredient::any_damage("wand")]
    }

    #[test]
    fn shaped_matches_at_each_offset_and_mirrored() {
        let [mirror, wand] = items();
        let pattern = Pattern::new(&[" M", "W "], &[('M', mirror), ('W', wand)]);
        let hand_mirror = recipe(InfusionForm::Shaped(pattern));
        for rows in [
            [" m ", "w  ", "   "],
            ["   ", "  m", " w "],
            ["m  ", " w ", "   "],
        ] {
            assert!(hand_mirror.matches(&mirror_grid(rows), done), "{rows:?}");
            assert!(!hand_mirror.matches(&mirror_grid(rows), |_| false));
        }
        assert!(!hand_mirror.matches(&mirror_grid(["mw ", "   ", "   "]), done));
        assert!(!hand_mirror.matches(&mirror_grid(["m  ", "w  ", "   "]), done));
    }

    #[test]
    fn shapeless_needs_every_item_and_the_research() {
        let hand_mirror = recipe(InfusionForm::Shapeless(items().into()));
        let both = mirror_grid(["w  ", "   ", "  m"]);
        assert!(hand_mirror.matches(&both, done));
        assert!(!hand_mirror.matches(&both, |_| false));
        assert!(!hand_mirror.matches(&mirror_grid(["w  ", "   ", "   "]), done));
    }

    #[test]
    fn the_tag_kind_needs_a_tag_on_every_input_and_the_research() {
        let linked = recipe(InfusionForm::ShapelessWithTags {
            ingredients: items().into(),
            tags: vec![("linked".into(), "1b".into())],
        });
        let mut both = mirror_grid(["w  ", "   ", "  m"]);
        assert!(!linked.matches(&both, done));
        for input in both.cells.iter_mut().flatten() {
            input.tags.insert("linked".into(), "1b".into());
        }
        assert!(linked.matches(&both, done));
        assert!(!linked.matches(&both, |_| false));
    }
}
