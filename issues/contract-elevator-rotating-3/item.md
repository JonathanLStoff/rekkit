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

# contract elevator_rotating: the shapeless recipe gives a white rotating elevator

Same mistakes. This changes the last expectation as above. Corrected steps, played and passed: [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:elevator[damage=0] 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:iron_ingot 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with minecraft:iron_ingot 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "openblocks:elevator_rotating", "==1"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "^(?!.*damage\\W+[1-9])(?=.*openblocks:elevator_rotating\\W)"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
