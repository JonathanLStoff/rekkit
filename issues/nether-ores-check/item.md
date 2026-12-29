---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: nether-ores
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: check in game that mob_set_target keeps a zombified piglin angry

No call for the anger timer was found in the mod API. If the target is dropped at once, it is a horizon gap.

## Resolution

### 2026-12-28T03:55:22Z · @conductor

The piglin scenarios pass: one 30 blocks away still arrives 400 ticks later.
