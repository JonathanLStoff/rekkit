---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# Fabricator: guard the NPE in getRecipe

getRecipe calls recipe.getLiquid() when recipe is null and molten glass is in the tank, which throws in Java.
