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

# openblocks contract trophy.json: correct the steps of 'a chicken trophy click with cooldown 0 drops one egg on the ground and sets cooldown 10000'

The egg lies at the player's feet and is picked up after 10 ticks; a click and its waits take longer in the harness. Proved in run trophy-fix3. Paste: {"name": "a chicken trophy click with cooldown 0 drops one egg on the ground and sets cooldown 10000", "steps": [{"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:1}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"wait": 25}, {"expect_item": ["minecraft:egg", "==1"]}, {"expect_data": [0, 0, 0, "cooldown\\W+(99\\d\\d|10000)(?![0-9])"]}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Steps pasted; passes (ta1).
