use rekkit_core::inventory::ItemStack;

use super::crucible::CrucibleRecipe;
use crate::aspects::list::AspectList;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrucibleCraft<'a> {
    pub recipe: &'a CrucibleRecipe,

    pub rounds: u32,

    pub output: ItemStack,

    pub vis: u32,

    pub left: AspectList,
}

pub fn choose<'a>(recipes: &'a [CrucibleRecipe], held: &AspectList) -> Option<&'a CrucibleRecipe> {
    recipes
        .iter()
        .filter(|recipe| takes_something(recipe) && recipe.matches(held))
        .rev()
        .max_by_key(|recipe| recipe.aspects.len())
}

pub fn craft<'a>(recipes: &'a [CrucibleRecipe], held: &AspectList) -> Option<CrucibleCraft<'a>> {
    let recipe = choose(recipes, held)?;
    let mut left = held.clone();
    let mut rounds = 0u32;
    while let Some(rest) = recipe.remove_matching(&left) {
        left = rest;
        rounds += 1;
    }
    let mut output = recipe.output.clone();
    output.count = output.count.saturating_mul(rounds);
    Some(CrucibleCraft {
        recipe,
        rounds,
        output,
        vis: recipe.vis.saturating_mul(rounds),
        left,
    })
}

fn takes_something(recipe: &CrucibleRecipe) -> bool {
    recipe.aspects.iter().any(|(_, amount)| amount > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect;

    fn aspects<const N: usize>(amounts: [(Aspect, i32); N]) -> AspectList {
        amounts.into_iter().collect()
    }

    fn recipe<const N: usize>(
        key: &str,
        count: u32,
        amounts: [(Aspect, i32); N],
    ) -> CrucibleRecipe {
        CrucibleRecipe::new(key, ItemStack::new(key, count), aspects(amounts), 5)
    }

    fn chosen<'a>(recipes: &'a [CrucibleRecipe], held: &AspectList) -> Option<&'a str> {
        choose(recipes, held).map(|recipe| recipe.key.as_str())
    }

    #[test]
    fn the_most_different_aspects_win_not_the_largest_amounts() {
        let one = recipe("one", 1, [(Aspect::Metal, 30)]);
        let two = recipe("two", 1, [(Aspect::Metal, 1), (Aspect::Magic, 1)]);
        let held = aspects([(Aspect::Metal, 40), (Aspect::Magic, 2)]);
        assert_eq!(chosen(&[one.clone(), two.clone()], &held), Some("two"));
        assert_eq!(chosen(&[two, one], &held), Some("two"));
    }

    #[test]
    fn a_larger_recipe_that_does_not_match_is_passed_over() {
        let recipes = [
            recipe("two", 1, [(Aspect::Metal, 1), (Aspect::Magic, 3)]),
            recipe("one", 1, [(Aspect::Metal, 1)]),
        ];
        let held = aspects([(Aspect::Metal, 4), (Aspect::Magic, 2)]);
        assert_eq!(chosen(&recipes, &held), Some("one"));
    }

    #[test]
    fn the_first_wins_a_tie() {
        let small = recipe("small", 1, [(Aspect::Fire, 1)]);
        let a = recipe("a", 1, [(Aspect::Metal, 1), (Aspect::Magic, 1)]);
        let b = recipe("b", 1, [(Aspect::Metal, 2), (Aspect::Fire, 2)]);
        let held = aspects([(Aspect::Metal, 9), (Aspect::Magic, 9), (Aspect::Fire, 9)]);
        let a_first = [small.clone(), a.clone(), b.clone()];
        assert_eq!(chosen(&a_first, &held), Some("a"));
        assert_eq!(chosen(&[small, b, a], &held), Some("b"));
    }

    #[test]
    fn rounds_grow_the_count_and_the_vis_and_leave_the_rest() {
        let recipes = [recipe("x", 2, [(Aspect::Metal, 8), (Aspect::Magic, 4)])];
        let held = aspects([(Aspect::Metal, 26), (Aspect::Magic, 12), (Aspect::Fire, 2)]);
        let craft = craft(&recipes, &held).unwrap();
        assert_eq!(craft.recipe, &recipes[0]);
        assert_eq!(craft.rounds, 3);
        assert_eq!(craft.output, ItemStack::new("x", 6));
        assert_eq!(craft.vis, 15);
        assert_eq!(craft.left, aspects([(Aspect::Metal, 2), (Aspect::Fire, 2)]));
    }

    #[test]
    fn the_exact_amounts_are_one_round_and_leave_nothing() {
        let recipes = [recipe("x", 1, [(Aspect::Metal, 8)])];
        let craft = craft(&recipes, &aspects([(Aspect::Metal, 8)])).unwrap();
        assert_eq!((craft.rounds, craft.output.count, craft.vis), (1, 1, 5));
        assert!(craft.left.is_empty());
    }

    #[test]
    fn only_the_chosen_recipe_is_repeated() {
        let recipes = [
            recipe("one", 1, [(Aspect::Metal, 1)]),
            recipe("two", 1, [(Aspect::Metal, 1), (Aspect::Magic, 1)]),
        ];
        let held = aspects([(Aspect::Metal, 5), (Aspect::Magic, 2)]);
        let craft = craft(&recipes, &held).unwrap();
        assert_eq!(craft.output, ItemStack::new("two", 2));
        assert_eq!(craft.left, aspects([(Aspect::Metal, 3)]));
    }

    #[test]
    fn the_output_can_pass_a_full_stack() {
        let recipes = [recipe("x", 3, [(Aspect::Metal, 1)])];
        let craft = craft(&recipes, &aspects([(Aspect::Metal, 100)])).unwrap();
        assert_eq!((craft.output.count, craft.vis), (300, 500));
    }

    #[test]
    fn nothing_matching_makes_nothing() {
        let recipes = [recipe("x", 1, [(Aspect::Metal, 8)])];
        assert_eq!(craft(&recipes, &aspects([(Aspect::Metal, 7)])), None);
        assert_eq!(craft(&recipes, &AspectList::new()), None);
        assert_eq!(craft(&[], &aspects([(Aspect::Metal, 8)])), None);
    }

    #[test]
    fn a_recipe_that_takes_nothing_is_never_chosen() {
        let recipes = [
            recipe("empty", 1, []),
            recipe("zero", 1, [(Aspect::Metal, 0), (Aspect::Magic, 0)]),
        ];
        assert_eq!(craft(&recipes, &aspects([(Aspect::Metal, 8)])), None);
    }
}
