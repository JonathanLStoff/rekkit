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

# openblocks contract trophy.json: correct the steps of 'an enderman trophy click throws an ender pearl and counts its cooldown from 10 down to 0'

The pearl moves about a block a tick, so it is beyond 8 blocks, and the 10 ticks are over, when the harness looks. Proved in run trophy-fix3. Paste: {"name": "an enderman trophy click throws an ender pearl and counts its cooldown from 10 down to 0", "steps": [{"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:18}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"expect_entity": ["minecraft:ender_pearl", ">=1"], "radius": 100}, {"wait": 15}, {"expect_data": [0, 0, 0, "cooldown\\W+0(?![0-9])"]}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Steps pasted; passes (ta1).
