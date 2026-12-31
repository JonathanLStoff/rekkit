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

# openblocks contract trophy.json: correct the steps of 'a second click during the cooldown drops nothing and does not reset it: after 100 ticks the cooldown reads 98xx'

The harness's interact step empties the inventory, so the first egg is gone when it is counted, and 98xx is too narrow for its waits. Proved in run trophy-fix3. Paste: {"name": "a second click during the cooldown drops nothing and does not reset it: after 100 ticks the cooldown reads 98xx", "steps": [{"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:1}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"wait": 25}, {"expect_item": ["minecraft:egg", "==1"]}, {"interact": [0, 0, 0]}, {"wait": 25}, {"expect_item": ["minecraft:egg", "==0"]}, {"expect_entity": ["minecraft:item", "==0"], "radius": 3}, {"expect_data": [0, 0, 0, "cooldown\\W+9[89]\\d\\d\\b"]}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Steps pasted; passes (ta1).
