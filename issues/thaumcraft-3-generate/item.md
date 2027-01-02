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

# thaumrust_3: generate cinnabar and amber ore natively in flat worlds with features off

ThaumcraftWorldGenerator#generateSurface:178-200 has no flat check; biome modifiers do not reach such worlds. Needs Rust in hooks/, without doubling the ore where the modifier applies. Issue thaumcraft-3-cinnabar-5 is closed as fixed but is not.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

In the ticket tc3-flat-worlds.
