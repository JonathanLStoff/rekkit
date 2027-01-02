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

# thaumrust_3: load the recipe files into RecipeBook at start-up

In mods/thaumrust_3/src, RecipeBook::load is called only from the tests in src/recipes/book.rs, so no arcane, infusion or crucible recipe file is read in the game yet. The loader also has to read subfolders (recipe/infusion/blocks/). Skip this if a wiring ticket already covers it.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
