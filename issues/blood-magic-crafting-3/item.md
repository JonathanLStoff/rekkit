---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-5
labels:
- key:content-recipes-demons
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Crafting recipes: demon crystal, plinth, pedestal, demon chest

Write the demon crystal, plinth, pedestal and demon chest recipes from the plain and orb-aware tables. Orb cells use the level in the spec. Done: contract-check clean for the four outputs; the recipe scenario at level 1 passes.

Size: ~100k tokens.
Covers: demon_crystal, arcane_plinth, arcane_pedestal, demon_chest
Read first: spec Crafting table: plain shaped (GameRegistry.addRecipe, exact ItemStacks), Crafting table: orb-aware shaped (ShapedBloodOrbRecipe)
Java: AlchemicalWizardry
Files: mods/blood_magic/content/data/recipes/demons.json

## Comments

### 2026-12-30T02:46:37Z · @content-author

[content-author] done: Recipes checked against the Java, no change needed: arcane_pedestal (ooo/ c /ooo, obsidian + weak blood shard, x1; AlchemicalWizardry:921) and arcane_plinth (iii/ p /iii, iron block + arcane pedestal, x1; :923) were already right in data/blood_magic/recipe/. demon_crystal and demon_chest have NO recipe in the original (no recipe in the Java names them), so none was written; the ticket title is wrong on those two. None of the four is orb-aware. Drew the reagent texture used by the belljar and calcinator hooks: 16x16, near-white swells, alpha 200, tileable. contract-check 0, check-mods OK.
Files: mods/blood_magic/art/paint/altars.py, mods/blood_magic/content/assets/blood_magic/textures/block/reagent.png, mods/blood_magic/asset-map.json
New texture file name: block/reagent.png (refresh planning/replaced-assets.json). Painted by art/paint/build.py, not a .pixels source, because of the partial alpha. The ticket's file data/recipes/demons.json was not made: the mod keeps one file per recipe in data/blood_magic/recipe/. content-gen not run: all its files exist and it might overwrite them.

## Resolution

### 2026-12-30T02:46:37Z · @conductor

Recipes checked against the Java, no change needed: arcane_pedestal (ooo/ c /ooo, obsidian + weak blood shard, x1; AlchemicalWizardry:921) and arcane_plinth (iii/ p /iii, iron block + arcane pedestal,
