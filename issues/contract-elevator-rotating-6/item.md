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

# contract elevator_rotating: a stack of metadata 0 placed on the floor gives a WHITE rotating elevator

It reads block 0 0 0 of the world. What is expected stays the same; only how it gets there or is read changes. Corrected steps, played and passed: [{"hold": "openblocks:elevator_rotating[damage=0]"}, {"use": "openblocks:elevator_rotating", "on": [0, -1, 0]}, {"wait": 2}, {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0], "expect": "(?i)color\\W+white"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
