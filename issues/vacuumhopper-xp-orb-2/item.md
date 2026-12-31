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

# vacuumhopper: XP orb partial fill, Java removes the orb but the spec says it stays

TileEntityVacuumHopper.onEntityCollidedWithBlock (openblocks/common/tileentity/TileEntityVacuumHopper.java:224-230): fill(newFluid, true) then entity.func_70106_y() regardless of the fill result. The outline attribute says 'orb removed even when the tank takes only part', but the spec hazard says 'the orb stays in the world with the points that did not fit (decided, see Open questions)'. The two disagree; the contract follows the decided text. Needs the user's decision recorded in the spec's open questions.

## Resolution

### 2026-12-30T01:12:46Z · @conductor

Same as vacuumhopper-xp-orb: decided and corrected in the features file.
