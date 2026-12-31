---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: require crucible recipes in the recipe/research test once their files exist

the_mods_recipes_and_research_find_each_other (src/research/mod.rs) only asserts grid > 0, since there are no thaumrust_3:crucible recipe files. After thaumcraft-3-recipes-3 writes them, also assert crucible > 0 and remove the comment above it, or the crucible half can pass while checking nothing.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
