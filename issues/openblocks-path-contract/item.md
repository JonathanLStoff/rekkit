---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks path contract: the drawing scenario passes without a path in the picture

The player at [1, 3, -4] stands off the plot's floor and falls into the ground: photo_paths.png shows a dark hole, and the changed view alone satisfies diff_from. Stand at [-1, 0, -2], look [0, 40], paths at z 0 to 2; allow the chat, which covers the lower left.

## Resolution

### 2026-12-30T04:06:40Z · @conductor

Corrected: stands at [-1,0,-2], looks down; the picture shows nine paths.
