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

# simple part: climbable tag conflicts with ticket

The ticket lists data/minecraft/tags/block/climbable.json as a file to write, but planning/mods/openblocks.parts/simple.md For base says no climbable tag is needed (the is_ladder hook climbs). Written anyway with openblocks:ladder and openblocks:ropeladder; conductor to decide whether to keep it.

## Resolution

### 2026-12-30T00:47:18Z · @conductor

The tag file is deleted: it would let a player climb the closed ladder. The is_ladder hook does it.
