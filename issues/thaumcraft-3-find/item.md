---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: find research by recipe output and recipes by research in recipes/book.rs

getCraftingRecipeKey (ThaumcraftApi:275-287, first match in recipe order, damageable outputs by item only, "" if none) and craftingRecipesForResearch need the loaded recipes, so they were not done here. Check that the recipes/book.rs ticket covers them.

## Resolution

### 2026-12-28T05:25:38Z · @conductor

Now part of tc3-research-loose-ends.
