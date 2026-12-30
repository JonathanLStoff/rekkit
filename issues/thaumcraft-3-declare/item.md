---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: declare glue::aspect_table and glue::recipe_types in hooks/src/glue/mod.rs

The o1 tickets thaumcraft-3-aspects-2 (glue/aspect_table.rs) and thaumcraft-3-recipe (glue/recipe_types.rs) fill these files, but neither lists glue/mod.rs, it is not in this ticket's files, and the o2 and o3 module tickets do not name them. Undeclared, the files would never be compiled. Declare them before those two tickets start, for example in thaumcraft-3-aura-5, which already edits glue/mod.rs, if it runs first.

## Resolution

### 2026-12-28T04:56:42Z · @conductor

Code written and connected in lib.rs; what is left (clippy, undeclared files, the reload listener) is one ticket: tc3-wire-loose-ends.
