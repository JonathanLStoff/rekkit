---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_a-config-recipes
- mod:mystcraft
- role:domain-builder-pro
- step:2
- ticket
blocked_by: ['@mystcraft-contracts-config', '@mystcraft-contracts-b-19']
---

# mystcraft: Config categories and recipe toggles

Five config categories; ink vial always, seven recipes gated by their general toggle. Ink vial takes two black dye and the vanilla potion (id 373), empty container is the glass bottle; the other six recipes use the ingredients in the spec's Recipes table (feather and the ids are inferred from other 1.4.7 mods). Done: toggling each option removes exactly its recipe; the ink vial is always registered.

Size: ~80k tokens.
Covers: mystcraft_config, recipe_toggles
Read first: spec Config, Recipes
Java: MystConfig#MystConfig, RecipesMyst#addRecipes
Files: mods/mystcraft/src/config.rs, mods/mystcraft/src/recipes.rs
