---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: unit tests for recipe NBT matching (arcane, infusion and the NBT-list kind)

The original registers no recipe of the NBT-list kind and none carrying NBT was found in Config, so no scenario can reach it. Test in Rust: a recipe tag absent or different on the input fails, equal passes, extra tags pass (ShapedArcaneCraftingRecipes:78-88); the NBT kind needs any one listed tag on every input (ShapelessInfusionCraftingWithNBTRecipes:36-74).

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
