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

# flag outline: 'placed with the player's yaw when standing' is not what the Java does

TileEntityFlag.onBlockPlacedBy (Java lines 65-74): the player's yaw is used only when orientation.up() is DOWN, which a player placement never produces (checkBlock refuses XN_YN, BlockFlag lines 94-96). A standing flag gets ang = -BlockUtils.getRotationFromDirection(side.opposite()), so a flag clicked on a top face gets angle 90 and one clicked on the north face of a wall gets -180. The contract uses those values.

## Resolution

### 2026-12-30T01:41:21Z · @conductor

Corrected from TileEntityFlag.onBlockPlacedBy: the clicked face gives the angle (90 on a top face), never the player's yaw.
