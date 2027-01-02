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

# thaumrust_3 hooks: 84 dead-code errors under clippy -D warnings

All 'never used/read/constructed', in files of other tickets: particle_bore.rs 13, particle_block.rs 11, aspect_icon.rs 10, zombies.rs 7, aspect_table.rs 5 and about 18 more. Probably callers not written yet; what stays unused after the wiring must go.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
