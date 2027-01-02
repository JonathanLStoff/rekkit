---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: blockbreaker breaks on every neighbour update while powered, not only on a rising edge

features.json blockbreaker attributes say a rising redstone edge breaks the target once and a falling edge does nothing. TileEntityBlockBreaker#setRedstoneSignal (lines 60-69) has no edge check: any neighbour update while the signal is true calls triggerBreakBlock again, and onNeighbourChanged (lines 137-141) passes the current power state. Breaking air or a blocked cell does nothing, so only a refilled target shows it. The attribute should say any neighbour update while powered breaks the target, and the falling-edge statement should stay.

## Resolution

### 2026-12-30T01:21:26Z · @conductor

Corrected in outline and features: no edge check; a powered breaker breaks at every neighbour update. A scenario proves it.
