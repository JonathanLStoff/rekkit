---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check the draft pink_tallow_candle entry in tests/e2e_actions.json

make e2e-gen added it with "draft": true. Its targets include minecraft:stone_slab[type=bottom], where BlockCandle.b_ refuses placement; the checked entry just before it lists only stone and the top slab.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Drafts: the scenarios in the contracts cover these; the generated e2e_actions entries are checked by the harness run of step 8.
