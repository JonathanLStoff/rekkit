---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: make glue/blocks/held.rs visible to the crate and use it in golems/lid.rs

`mod held` in glue/blocks/mod.rs is private, so lid.rs has its own copy of the wait-for-the-right-part list.

## Resolution

### 2026-12-29T00:40:26Z · @conductor

Done, or in tc3-door-owner / horizon-mod-scale.
