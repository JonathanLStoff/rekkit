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

# contract fan: powered fan with angle 0 pushes a pig in its cone toward -z

A pig with NoAI:1b does not move in today's game whatever its motion. Use a pig with movement speed 0. What is expected stays the same; only how it gets there or is read changes. Corrected steps, played and passed: [{"setblock": [0, 0, 4, "openblocks:fan"]}, {"setblock": [1, 0, 4, "minecraft:redstone_block"]}, {"summon": "minecraft:pig", "at": [0, 1, 2], "nbt": "{attributes:[{id:\"minecraft:movement_speed\",base:0.0d}]}"}, {"wait": 5}, {"command": "data get entity @e[type=minecraft:pig,limit=1,sort=nearest] Pos[2]", "save": "z0"}, {"wait": 20}, {"command": "data get entity @e[type=minecraft:pig,limit=1,sort=nearest] Pos[2]", "save": "z1"}, {"expect_value": "$z0 - $z1 > 0.05"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
