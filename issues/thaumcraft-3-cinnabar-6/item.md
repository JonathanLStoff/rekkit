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

# thaumrust_3: cinnabar and amber must generate in flat worlds with features off

flat_without_features stops biome features, so the ore biome modifiers never run there. Native code must run the two steps only in such worlds, without doubling them elsewhere.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-flat-worlds.
