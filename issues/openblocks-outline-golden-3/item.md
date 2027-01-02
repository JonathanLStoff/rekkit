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

# openblocks outline: golden eye tooltip, throw sound and debug line

ItemGoldenEye 125-129: the tooltip is only 'Locked', no name. 111: the sound plays at the player, not at the entity. 58-64 and 99-106: the debug line comes for every structure found on a learn and on a successful throw, not on a failed one.

## Resolution

### 2026-12-30T02:34:56Z · @conductor

Corrected in 644d184c (ItemGoldenEye.java 58-64, 99-106, 111, 125-129).
