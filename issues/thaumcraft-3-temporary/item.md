---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: temporary TRACE error lines are in the golem and wand hooks

body.rs (save, set_attributes, look) and casting_wand.rs (item_interact_mob) have log::error! lines marked // TRACE, added by another session during this ticket. They must be removed once that session is done.

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
