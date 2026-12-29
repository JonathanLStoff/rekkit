---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-5
labels:
- key:content-recipes-demons
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Crafting recipes: demon crystal, plinth, pedestal, demon chest

Write the demon crystal, plinth, pedestal and demon chest recipes from the plain and orb-aware tables. Orb cells use the level in the spec. Done: contract-check clean for the four outputs; the recipe scenario at level 1 passes.

Size: ~100k tokens.
Covers: demon_crystal, arcane_plinth, arcane_pedestal, demon_chest
Read first: spec Crafting table: plain shaped (GameRegistry.addRecipe, exact ItemStacks), Crafting table: orb-aware shaped (ShapedBloodOrbRecipe)
Java: AlchemicalWizardry
Files: mods/blood_magic/content/data/recipes/demons.json
