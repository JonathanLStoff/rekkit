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

# thaumrust_3: clippy warnings in the hooks crate, outside worldgen

80 warnings with cargo clippy --all-targets, which fail under -D warnings. Seen among them: a collapsible if in glue/entities/special_items.rs:780 and the unread field tint_index in glue/client/particle_bore.rs:197. Other tickets were still writing at the time, so count again once they are done.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
