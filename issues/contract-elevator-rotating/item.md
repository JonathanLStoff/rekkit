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

# contract elevator_rotating: a broken rotating elevator drops one item with its colour as damage

The reply writes components before the id, so 'elevator_rotating.*damage' never matches; look for both in any order. What is expected stays the same; only how it gets there or is read changes. Corrected steps, played and passed: [{"setblock": [0, 0, 0, "openblocks:elevator_rotating[facing=south]"]}, {"use": "minecraft:red_dye", "on": [0, 0, 0]}, {"wait": 5}, {"command": "gamemode spectator"}, {"ctl": ["command", "setblock {x} {y} {z} minecraft:air destroy"], "at": [0, 0, 0]}, {"wait": 20}, {"expect_entity": ["minecraft:item", "==1"], "radius": 3}, {"ctl": ["command", "data get entity @e[type=item,distance=..3,limit=1] Item"], "expect": "^(?=.*openblocks:elevator_rotating\\W)(?=.*damage\\W+14(?![0-9]))"}, {"command": "gamemode creative"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
