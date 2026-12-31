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

# contract cannon: "a shot aimed at a stone block 8 blocks south lands beyond it, about 9 "

The block stood 10 blocks from the player, out of the click's reach: the player goes there and back. What it expects is unchanged. Paste: {"name": "a shot aimed at a stone block 8 blocks south lands beyond it, about 9 to 10 blocks south of the cannon [b]", "for": ["cannon", "entity_item_projectile"], "level": 3, "covers": ["pointing: the pointer item (base's) calls onPointingStart and onPointingEnd; the end sets the target: the lob scale is 5 + horizontal + 4 x vertical distance clamped to 20..75; pitch, yaw and speed come from the trajectory"], "area": [6, 16], "steps": [{"setblock": [0, 0, 0, "openblocks:cannon"]}, {"setblock": [0, 0, 8, "minecraft:stone"]}, {"hold": "openblocks:pointer"}, {"key": "shift", "action": "down"}, {"wait": 5}, {"interact": [0, 0, 0], "keep": true}, {"wait": 5}, {"expect_message": "Selected cannon for targeting"}, {"tp": [0, 0, 5]}, {"wait": 10}, {"interact": [0, 0, 8], "keep": true}, {"wait": 5}, {"expect_message": "Pointed cannon at -?\\d+, -?\\d+, -?\\d+"}, {"key": "shift", "action": "up"}, {"tp": [0, 0, -2]}, {"wait": 200}, {"setblock": [-1, 0, 0, "minecraft:chest"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:stone 1"], "at": [-1, 0, 0]}, {"setblock": [1, 0, 0, "minecraft:redstone_block"]}, {"wait": 60}, {"expect_entity": ["minecraft:item", ">=1"], "radius": 12}, {"expect_entity": ["minecraft:item", "==0"], "radius": 9}]}

## Resolution

### 2026-12-30T10:37:42Z · @conductor

Steps pasted; passes in a window (ca2).
