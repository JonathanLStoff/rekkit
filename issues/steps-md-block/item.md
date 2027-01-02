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

# steps.md Block states: the guide has three facings, not six

planning/mods/openblocks.steps.md line 43 says 'facing = up() (six values) and turn 0 to 3'. THREE_FOUR_DIRECTIONS (OpenModsLib BlockRotationMode.java:259-272) lists 12 orientations whose up() is YP, ZN or XN only: facing up, north or west, four turns each. Writer B's six-facing scenario was invalid. Verify the Orientation naming convention before the builder reads it.

## Resolution

### 2026-12-30T02:20:54Z · @conductor

Corrected in 7e83d170 (BlockRotationMode.java 259-272).
