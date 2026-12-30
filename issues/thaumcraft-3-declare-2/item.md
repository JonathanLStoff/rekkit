---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: declare and connect glue::recipe_types when thaumcraft-3-recipe creates it

hooks/src/glue/recipe_types.rs does not exist in the working tree or in git history. The files listed by thaumcraft-3-recipe do not include glue/mod.rs or lib.rs, so the new file would again go uncompiled. Add both files to that ticket, with `pub mod recipe_types;` and its register call in lib.rs.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
