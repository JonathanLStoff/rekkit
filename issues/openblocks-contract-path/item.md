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

# openblocks contract path: the drawing scenario fills world coordinates, not its plot

It runs the command 'fill 0 0 0 2 0 2 openblocks:path'; openblocks.steps.md line 97 says a command has the world's coordinates. Nine setblock steps would do it. Read from the contract, not yet played.

## Resolution

### 2026-12-30T03:15:01Z · @conductor

Corrected: nine build steps in the plot.
