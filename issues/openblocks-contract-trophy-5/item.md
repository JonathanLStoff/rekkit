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

# openblocks contract trophy.json: correct the steps of 'a squid trophy click puts water in the player's head cell and counts its cooldown from 10'

A cooldown of 10 ticks is over before the harness can read it. Proved in run trophy-fix3. Paste: {"name": "a squid trophy click puts water in the player's head cell and counts its cooldown from 10", "steps": [{"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:20}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_block": [0, 1, -2, "water(?![a-z_])"]}, {"wait": 15}, {"expect_data": [0, 0, 0, "cooldown\\W+0(?![0-9])"]}, {"setblock": [0, 1, -2, "minecraft:air"]}, {"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:20,cooldown:500}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_block": [0, 1, -2, "air(?![a-z_])"]}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Steps pasted; passes (ta1).
