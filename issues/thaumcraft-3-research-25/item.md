---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: research test should require crucible recipes

the_mods_recipes_and_research_find_each_other in src/research/mod.rs says crucible recipes have no files yet and only asserts grid > 0, so it passes with none; it can now assert crucible == 11.

## Resolution

### 2026-12-28T06:50:48Z · @conductor

In the text of the ticket that does it.
