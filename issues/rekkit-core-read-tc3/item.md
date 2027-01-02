---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: rekkit-core-3
labels:
- core
- for:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# rekkit_core: read a stack's NBT tags by name

Recipe ingredients compare single NBT tags (ShapedArcaneCraftingRecipes:78-87), but inventory::ItemStack only has `extra`, text that only the engine glue reads. The worktable and altar need the tags as name -> typed text to fill GridItem.tags.

## Resolution

### 2026-12-28T03:59:49Z · @conductor

Done by tc3-core-additions: XorShift64::below and unit; ItemStack::tag and component (rekkit_core 0.1.6, only additions).
