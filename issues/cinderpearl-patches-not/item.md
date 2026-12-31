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

# Cinderpearl patches are not excluded from flat worlds

ThaumcraftWorldGenerator#generateSurface (line 128) skips flat worlds. The biome modifier has no such condition, so a superflat world set to desert with features on may generate cinderpearl.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-content-loose-3.
