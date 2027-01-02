---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# flag spec: its colours are not the dyes' names, the steps' text says the player's yaw places it

BlockFlag's 16 colours are its own list (0 green 14C600, 1 blue 29329C, ...). The block entity keeps colorIndex, the state has no colour. A flag is placed by the clicked face and its angle, not by the yaw alone.

## Resolution

### 2026-12-30T09:25:25Z · @conductor

The port follows BlockFlag's own list; 16 colours looked at on floor and wall.
