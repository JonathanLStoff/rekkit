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

# thaumrust_3: hooks crate fails clippy -D warnings on unused glue functions

cargo clippy on mods/thaumrust_3/hooks with -D warnings gives 91 errors, seen as dead code in files such as glue/aspect_table.rs, glue/research.rs, glue/recipe_types.rs, glue/client/aspect_icon.rs, glue/client/particle_block.rs, glue/client/particle_bore.rs, glue/items/casting_wand.rs. Their callers belong to other tickets; check again once those are wired.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-fixes-a.
