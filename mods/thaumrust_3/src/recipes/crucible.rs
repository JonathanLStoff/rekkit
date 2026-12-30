//! Crucible recipes, made from the aspects dissolved in a crucible.

use rekkit_core::inventory::ItemStack;

use crate::aspects::list::AspectList;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrucibleRecipe {
    /// The research the recipe belongs to.
    pub research: String,
    /// The recipe's own key, the same as `research` unless one is given.
    pub key: String,
    pub output: ItemStack,
    /// What one craft takes from the crucible.
    pub aspects: AspectList,
    pub vis: u32,
}

impl CrucibleRecipe {
    pub fn new(
        research: impl Into<String>,
        output: ItemStack,
        aspects: AspectList,
        vis: u32,
    ) -> Self {
        let research = research.into();
        Self {
            key: research.clone(),
            research,
            output,
            aspects,
            vis,
        }
    }

    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Whether the crucible holds at least the recipe's amount of each aspect.
    /// The research and the vis are not checked here.
    pub fn matches(&self, held: &AspectList) -> bool {
        self.aspects
            .iter()
            .all(|(aspect, amount)| held.amount(aspect) >= amount)
    }

    /// What is left of `held` after one craft; `None` if there is too little.
    pub fn remove_matching(&self, held: &AspectList) -> Option<AspectList> {
        let mut left = held.clone();
        self.aspects
            .iter()
            .all(|(aspect, amount)| left.reduce(aspect, amount))
            .then_some(left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect;

    fn aspects<const N: usize>(amounts: [(Aspect, i32); N]) -> AspectList {
        amounts.into_iter().collect()
    }

    fn thaumium() -> CrucibleRecipe {
        CrucibleRecipe::new(
            "THAUMIUM",
            ItemStack::new("thaumium_ingot", 1),
            aspects([(Aspect::Metal, 8), (Aspect::Magic, 4)]),
            5,
        )
    }

    #[test]
    fn the_own_key_is_the_research_unless_given() {
        assert_eq!(thaumium().key, "THAUMIUM");
        let keyed = thaumium().with_key("THAUMIUM2");
        assert_eq!(keyed.research, "THAUMIUM");
        assert_eq!(keyed.key, "THAUMIUM2");
    }

    #[test]
    fn more_than_enough_leaves_the_rest_and_other_aspects() {
        let held = aspects([(Aspect::Metal, 17), (Aspect::Magic, 9), (Aspect::Fire, 2)]);
        assert!(thaumium().matches(&held));
        let once = thaumium().remove_matching(&held).unwrap();
        assert_eq!(
            once,
            aspects([(Aspect::Metal, 9), (Aspect::Magic, 5), (Aspect::Fire, 2)])
        );
        let twice = thaumium().remove_matching(&once).unwrap();
        assert_eq!(
            twice,
            aspects([(Aspect::Metal, 1), (Aspect::Magic, 1), (Aspect::Fire, 2)])
        );
        assert_eq!(thaumium().remove_matching(&twice), None);
    }

    #[test]
    fn the_exact_amounts_leave_nothing() {
        let held = aspects([(Aspect::Metal, 8), (Aspect::Magic, 4)]);
        assert!(thaumium().matches(&held));
        assert_eq!(thaumium().remove_matching(&held), Some(AspectList::new()));
    }

    #[test]
    fn too_little_of_any_aspect_does_not_match() {
        for held in [
            aspects([(Aspect::Metal, 8), (Aspect::Magic, 3)]),
            aspects([(Aspect::Metal, 7), (Aspect::Magic, 4)]),
            aspects([(Aspect::Metal, 64)]),
            AspectList::new(),
        ] {
            assert!(!thaumium().matches(&held), "{held:?}");
            assert_eq!(thaumium().remove_matching(&held), None, "{held:?}");
        }
    }
}
