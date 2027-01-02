---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# contract elevator_rotating: a rotating elevator with no dye has the colour BLACK in its tile entity

It reads block 0 0 0 of the world. What is expected stays the same; only how it gets there or is read changes. Corrected steps, played and passed: [{"setblock": [0, 0, 0, "openblocks:elevator_rotating[facing=south]"]}, {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0], "expect": "(?i)color\\W+black"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
