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

# contract cannon: "a target more than 128 blocks away is refused: the next shot keeps the"

CHANGES WHAT IS EXPECTED: the default aim is level (line 47, see the default aim), so the shot lands 5 to 12 blocks away, not 49; the saved target is read too. The player also has to stand near enough to click. Paste: {"name": "a target more than 128 blocks away is refused: the next shot keeps the level default aim and lands 5 to 12 blocks away [b]", "for": ["cannon"], "level": 3, "covers": ["targets more than 128 blocks from the cannon are refused (the target stays as it was)"], "area": [6, 136], "steps": [{"setblock": [0, 0, 0, "openblocks:cannon"]}, {"setblock": [0, 0, 130, "minecraft:stone"]}, {"hold": "openblocks:pointer"}, {"key": "shift", "action": "down"}, {"wait": 5}, {"interact": [0, 0, 0], "keep": true}, {"wait": 5}, {"expect_message": "Selected cannon for targeting"}, {"tp": [0, 0, 127]}, {"wait": 10}, {"interact": [0, 0, 130], "keep": true}, {"wait": 5}, {"expect_message": "Pointed cannon at -?\\d+, -?\\d+, -?\\d+"}, {"key": "shift", "action": "up"}, {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0], "expect": "^(?=[\\s\\S]*targetPitch: 0\\.0d)(?=[\\s\\S]*targetSpeed: 1\\.4d)"}, {"tp": [0, 0, -2]}, {"wait": 150}, {"setblock": [-1, 0, 0, "minecraft:chest"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:stone 1"], "at": [-1, 0, 0]}, {"setblock": [1, 0, 0, "minecraft:redstone_block"]}, {"wait": 40}, {"expect_entity": ["minecraft:item", "==1"], "radius": 14}]}

## Resolution

### 2026-12-30T10:37:42Z · @conductor

TileEntityCannon.java:47 and 72: the default target pitch is 0. Expectation changed; passes in a window (ca2).
