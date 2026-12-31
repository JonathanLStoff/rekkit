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

# thaumrust_3: clippy errors in the hooks crate

cargo clippy --all-targets -D warnings fails at glue/entities/special_items.rs:55 and :791 (collapsible_if), glue/items/casting_wand.rs:114, glue/research.rs:93 and :174, glue/blocks/alembic.rs:27, glue/blocks/crucible.rs:86.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
