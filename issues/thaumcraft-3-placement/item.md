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

# thaumrust_3: a placement modifier that keeps cinderpearl patches out of flat worlds

No data placement tests for a flat world. Register one in hooks beside greatwood_chunk (glue/worldgen/greatwood.rs, which has the FLAT list), then put it first in worldgen/placed_feature/cinderpearl_patch.json.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-flat-worlds.
