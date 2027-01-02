---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: `aspect set|get` must call glue::blocks::alembic::set and get

11 of the 13 alembic scenarios (all but the two placing ones) set or read the contents with this command, which the spec gives to lk-test-commands; it is not in the hooks crate yet.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket lk-test-commands (its text names this issue).
