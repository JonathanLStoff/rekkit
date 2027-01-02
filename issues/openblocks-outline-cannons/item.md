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

# openblocks outline: cannon's 128-block target refusal is not in the original

The outline attribute 'targets more than 128 blocks from the cannon are refused' has no source in the Java: TileEntityCannon#setTarget (TileEntityCannon.java:183-204) has no range check, and the only target source, MetaPointer#onItemRightClick (MetaPointer.java:31), casts a 10-block ray. Any refusal would be a port guard (decision 2), not a classic rule; the outline should say so or drop it.

## Resolution

### 2026-12-30T01:04:10Z · @conductor

Not a mistake: the ray limits the target to 10 blocks from the player, not from the cannon. A player selects the cannon, walks away and points, so the distance from the cannon is unbounded in the original; the 128 limit is the port's stated guard (world.md, Hazards).
