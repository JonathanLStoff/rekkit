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

# vacuumhopper: level of the 'saves ... side sets and disabled flag' attribute

The outline gives this attribute L3, but test-plan levels make a save-and-reload test L5 (persistence). The contract needs both: a level-3 scenario reading the saved data and a level-5 reload scenario. The outline's level should name the level it is proved at. Java: TileEntityVacuumHopper.func_145841_b (line 241-244) writes only the inventory, so the tank and sides are not saved by the original; the spec's hazard asks the port to save them, which the contract follows.

## Resolution

### 2026-12-30T01:12:46Z · @conductor

Corrected: the saving attributes of the five machines are level 5 now.
