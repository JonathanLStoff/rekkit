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

# trophy outline: attribute 'each of the 25 kinds' names 'summon' for the arrow and the ender pearl

TrophyHandler.Trophy: SkeletonBehavior (arrow) and EndermanBehavior (ender pearl) are the only behaviours; no 'summon' behaviour exists in openblocks.trophy.* (SkeletonBehavior.java:9-17, EndermanBehavior.java:10-18). The word 'summon' in the outline's list is not from the Java; the contract uses the mob names.

## Resolution

### 2026-12-30T01:48:40Z · @conductor

The word named the port's way of spawning them (the engine's summon), not a behaviour; taken out of the attribute.
