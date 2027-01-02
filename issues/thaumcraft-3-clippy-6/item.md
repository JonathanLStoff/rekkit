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

# thaumrust_3: clippy warnings in crucible.rs and special_items.rs

cargo clippy on mods/thaumrust_3/hooks reports useless_conversion at glue/blocks/crucible.rs:86 and collapsible_if at glue/entities/special_items.rs:791; both files belong to other tickets.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
