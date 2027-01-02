---
created: 2026-12-26
updated: 2026-12-26
type: bug
status: open
priority: high
epic: industrialcraft-2
labels:
- mod:inrustrialcraft_2
- step:8
---

# Generator's full energy store looks like a finished progress bar

Reported by the user: the generator's progress bar fills up and it never burns another item.

Measured in the live game, 4 coal each:
- nothing beside it: stops at 4,000 EU with 3 coal left (the original does too: `TileEntityBaseGenerator#needsFuel`)
- an MFE or BatBox beside it: burns all 4
- full, then given an MFE: starts again by itself and burns the rest

So the bar is the energy store. The original draws it as a red battery (`GUIGenerator.png`, 176,14, 24x17); ours is a white progress arrow. Draw it as a store. If a generator stops while a consumer beside it still has room, that is another fault: note the setup here.

The scenario "burns coal into a full 4000 EU store" (`scenarios/generators.py`) puts in one coal and asks that none is left, so it cannot see this. It needs `repeat` and `stall` (planning/test-plan.md).
