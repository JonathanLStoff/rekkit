---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: unit test that every shipped arcane, infusion and crucible recipe file loads

make check-mods does not run RecipeBook::load on content/data/thaumrust_3/recipe, so a wrong aspect key or symbol would only show in the game. A test that loads the folder, expects nothing refused and compares with facts.a.recipes of block_recipes.json would catch it.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
