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

# openblocks paintmixer contract: corrected steps for 'mixer drops its colour and levels with the item when broken [b]'

The mixer needs a pickaxe (material rock), and the player picks the item up before the check. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "mixer drops its colour and levels with the item when broken [b]", "for": ["paintmixer"], "level": 4, "covers": ["inventory, sync fields and levels are saved with the block and its drop"], "steps": [{"command": "clear @s"}, {"command": "gamemode survival @s"}, {"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {color:255,lvlCyan:1.5f}"], "at": [0, 0, 0]}, {"wait": 2}, {"hold": "minecraft:iron_pickaxe"}, {"break": [0, 0, 0]}, {"wait": 5}, {"tp": [0, 0, 0]}, {"wait": 15}, {"tp": [1, 0, 0]}, {"wait": 15}, {"tp": [0, 0, 1]}, {"wait": 15}, {"tp": [-1, 0, 0]}, {"wait": 15}, {"tp": [0, 0, -1]}, {"wait": 15}, {"expect_item": ["openblocks:paintmixer", "==1"]}, {"ctl": ["inventory"], "expect": "lvlCyan[\\s\\S]*1\\.5"}, {"ctl": ["inventory"], "expect": "color\\W+255[^0-9]"}, {"command": "gamemode creative @s"}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
