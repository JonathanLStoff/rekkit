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

# contract elevator_rotating: the shaped recipe gives the rotating elevator

Same mistakes as the elevator's recipe: block 0 0 0, and a written damage 0. This changes the last expectation: no damage other than 0 instead of a written 0. Corrected steps, played and passed: [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:iron_ingot 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.3 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.4 with minecraft:ender_pearl 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.5 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.6 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.7 with minecraft:iron_ingot 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.8 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "openblocks:elevator_rotating", "==1"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "^(?!.*damage\\W+[1-9])(?=.*openblocks:elevator_rotating\\W)"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
