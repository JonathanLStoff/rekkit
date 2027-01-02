---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: export IngredientRule to mods

Ingredient::rule is public, but its type horizon-mod-vocab item::crafting::IngredientRule is not in exports/crafting.rs, so a mod cannot match on it. derived_aspects.rs reads the components from the recipe's JSON instead.
