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

# contract bear_trap: the 'placed' scenario clicks the wrong side

`use` on [0,0,0] from z -1.5 clicks the stone's north side, so the block would go to [0,0,-1]; only a click on a top face places it (isOnTopOfSolidBlock) or, for the highlighter, it lands beside the stone. Click the floor: on [0,-1,0], expect at [0,0,0].

## Resolution

### 2026-12-30T04:54:21Z · @conductor

Click moved to the floor's top; scenario passes (rs1). The same click fixed in cannon, fan, flag, grave, projector and sponge.
