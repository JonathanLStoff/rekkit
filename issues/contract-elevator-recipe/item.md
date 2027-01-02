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

# contract elevator: the recipe of eight wool and an ender pearl gives a white elevator

The last step reads block 0 0 0 of the world: it needs {x} {y} {z} and "at". The saved id also comes after the components, and a white elevator saves none. This changes the last expectation: no damage other than 0 instead of a written 0. Corrected steps, played and passed: [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.3 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.4 with minecraft:ender_pearl 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.5 with minecraft:red_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.6 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.7 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.8 with minecraft:white_wool 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "openblocks:elevator", "==1"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "^(?!.*damage\\W+[1-9])(?=.*openblocks:elevator\\W)"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
