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

# openblocks outline: the golden eye's target height

EntityGoldenEye 78, 89, 92: the target's y is the start height (owner y + 1.62 - yOffset), minus 4 under 16 blocks; the outline leaves it open and says 'y minus 4' of the owner.

## Resolution

### 2026-12-30T02:34:56Z · @conductor

Corrected in 644d184c (EntityGoldenEye.java 78, 89, 92).
