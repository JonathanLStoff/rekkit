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

# thaumrust_3: keep cinderpearl patches out of flat worlds

ThaumcraftWorldGenerator#generateSurface line 128 skips flat worlds; the biome modifier cannot say so. Needs Rust in hooks/. Issue cinderpearl-patches-not is closed as fixed but is not.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-flat-worlds.
