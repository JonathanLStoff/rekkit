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

# openblocks: corrected scenario: the eraser at 13

The crafter puts remainders into the chest under it with the result, so its own slots are empty when the scenario looks there; the data is now read from the chest. Passed in img15. Paste: {"name": "an eraser of damage 13 comes back from a craft with damage 14 [b]", "level": 3, "covers": ["container copy with damage + 1 while damage < 14: fifteen crafts in all"], "steps": [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:epic_eraser[damage=13] 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:paper[lore=[\"x\"]] 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "minecraft:paper", "==1"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "damage[^a-z]+14(?![0-9])"}]}

## Resolution

### 2026-12-30T12:20:41Z · @conductor

Step pasted into epic_eraser (read the eraser of damage 14 from the chest); passes in im3/im4.
