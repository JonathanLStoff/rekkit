---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: gravity-gun-9
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun README: bring it up to date with blocks in flight, portals and settings warnings

mods/gravrust_gun/README.md does not say (1) that a block in flight is shown by a minecraft:block_display; (2) that held things follow their holder through portals to another dimension; (3) that a block landing in a portal is set down beside it; (4) under Settings, that a bad value or unknown name is warned of in logs/latest.log. Line 99 gives the missing shadow as Horizon not drawing one for this kind of entity: Horizon draws no declared entity at all, so the reason should mention the block display.

## Resolution

### 2026-12-29T08:11:28Z · @conductor

README updated on 2026-12-29.
