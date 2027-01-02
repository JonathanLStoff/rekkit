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

# openblocks ropeladder contract: 'a broken rope ladder drops one item' depends on who is faster

The player stands so near that the item is sometimes picked up before the check: failed in two runs, passed in others. Paste: {"steps": [{"command": "gamemode survival @s"}, {"setblock": [0, 0, 0, "openblocks:ropeladder[facing=south]"]}, {"tp": [0, 0, 2]}, {"look": [180, 0]}, {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, {"wait": 15}, {"command": "execute at @s run tp @e[type=item,distance=..12] @s"}, {"wait": 15}, {"expect_item": ["openblocks:ropeladder", "==1"]}, {"settings": {"ladder.infiniteMode": true}}, {"setblock": [0, 0, 0, "openblocks:ropeladder[facing=south]"]}, {"tp": [0, 0, 2]}, {"look": [180, 0]}, {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, {"wait": 15}, {"command": "execute at @s run tp @e[type=item,distance=..12] @s"}, {"wait": 15}, {"expect_item": ["openblocks:ropeladder", "==1"]}, {"expect_entity": ["minecraft:item", "==0"], "radius": 4}, {"settings": {"ladder.infiniteMode": false}}]}

## Resolution

### 2026-12-30T05:19:48Z · @conductor

Same; passes (run s1).
