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

# contract elevator_rotating: yaw 180 is written -180 by the game (two scenarios)

'a teleport turns the player to the back of a rotating elevator facing north: yaw 180' and 'colour and facing survive a chunk reload' expect [180.0f; the game says [-180.0f, the same direction. The expectation changes only in how the number is written. Corrected last step of both, its pattern played: {"ctl": ["command", "data get entity @s Rotation"], "expect": "\\[-?180\\.0*f"}

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The check takes 180 and -180, the same direction; passes (trans12).
