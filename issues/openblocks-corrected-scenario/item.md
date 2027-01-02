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

# openblocks: corrected scenario: the eraser after one craft

The crafter puts remainders into the chest under it with the result, so its own slots are empty when the scenario looks there; the data is now read from the chest. Passed in img15. Paste: {"name": "one craft with a new eraser leaves it with damage 1 in the crafter (the durability bar moves)", "level": 2, "covers": ["registered, stack size 1, max damage 15 (durability bar), glint, creative tab OpenBlocks, texture epic_eraser"], "steps": [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:epic_eraser 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:paper[lore=[\"x\"]] 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "minecraft:paper", "==1"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "damage[^a-z]+1(?![0-9])"}]}

## Resolution

### 2026-12-30T12:20:41Z · @conductor

Step pasted into epic_eraser (read the remainder from the chest); passes in im3/im4.
