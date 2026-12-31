---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: cluster_recipes in src/recipes/bonus.rs must give 2.0 experience

Line 176 writes experience 1.0 while the content recipes now give 2.0 (2 items at 1.0 each). It fails coppers_file_is_the_same_recipe and gives generated cluster recipes half the experience. Change it to 2.0, then re-run make agent-gate MOD=thaumrust_3 to the end; this must land before tc3-bellows-item can close.

## Resolution

### 2026-12-28T21:24:00Z · @conductor

In tc3-notes-tint / tc3-jar-weather.
