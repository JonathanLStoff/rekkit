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

# openblocks contract trophy.json: correct the steps of 'a snowman trophy click puts snow layers in the 8 cells around it, then waits out its cooldown of 10'

A cooldown of 10 ticks is over before the harness clicks again; the corrected steps set one of 500. Proved in run trophy-fix3. Paste: {"name": "a snowman trophy click puts snow layers in the 8 cells around it, then waits out its cooldown of 10", "steps": [{"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:23}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_blocks": [-1, 0, -1, 1, 0, 1, "minecraft:snow", "==8"]}, {"remove": [1, 0, 0]}, {"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:23,cooldown:500}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_block": [1, 0, 0, "air(?![a-z_])"]}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Steps pasted; passes (ta1).
