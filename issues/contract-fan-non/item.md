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

# contract fan: non-player entity 3.5 blocks east in the cone is pushed east, and its two controls (power 0, 11 blocks away)

The `use` step turns the player to the block, so the fan is placed at angle 0, not 90, and does not blow east. The two controls pass today only because of that. Place it from the east side. What is expected stays the same; only how it gets there or is read changes. Corrected steps, played and passed: [{"tp": [2, 0, 0]}, {"look": [90, 0]}, {"hold": "openblocks:fan"}, {"use": "openblocks:fan", "on": [0, -1, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "angle[^a-z]+(89|90)[^0-9]"]}, {"setblock": [0, 0, 1, "minecraft:redstone_block"]}, {"summon": "minecraft:armor_stand", "at": [3, 1, 0]}, {"wait": 2}, {"ctl": ["command", "data get entity @e[type=minecraft:armor_stand,limit=1,sort=nearest] Motion"], "expect": "\\[0\\.0[1-9]\\d*d"}] ; power 0: [{"tp": [2, 0, 0]}, {"look": [90, 0]}, {"hold": "openblocks:fan"}, {"use": "openblocks:fan", "on": [0, -1, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "angle[^a-z]+(89|90)[^0-9]"]}, {"summon": "minecraft:armor_stand", "at": [3, 1, 0]}, {"wait": 2}, {"ctl": ["command", "data get entity @e[type=minecraft:armor_stand,limit=1,sort=nearest] Motion"], "expect": "\\[0\\.0d, -?[0-9.]+d, 0\\.0d\\]"}] ; 11 blocks away: [{"tp": [2, 0, 0]}, {"look": [90, 0]}, {"hold": "openblocks:fan"}, {"use": "openblocks:fan", "on": [0, -1, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "angle[^a-z]+(89|90)[^0-9]"]}, {"setblock": [0, 0, 1, "minecraft:redstone_block"]}, {"summon": "minecraft:armor_stand", "at": [11, 1, 0]}, {"wait": 2}, {"ctl": ["command", "data get entity @e[type=minecraft:armor_stand,limit=1,sort=nearest] Motion"], "expect": "\\[0\\.0d, -?[0-9.]+d, 0\\.0d\\]"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The fan is placed from the east; the push may be any size above 0, and the blown away stand is removed after the test; passes (f1).
