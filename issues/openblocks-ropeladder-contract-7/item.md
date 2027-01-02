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

# openblocks ropeladder contract: 'breaking the top rope ladder of four' looks for items the player has picked up

The ropes go and four items drop, but the player at 2 blocks can take them before the check (passed in one run, failed in another). With the items fetched and counted it passed 3 of 3. Paste: {"steps": [{"command": "gamemode survival @s"}, {"setblock": [0, 0, 0, "openblocks:ropeladder[facing=south]"]}, {"setblock": [0, 1, 0, "openblocks:ropeladder[facing=south]"]}, {"setblock": [0, 2, 0, "openblocks:ropeladder[facing=south]"]}, {"setblock": [0, 3, 0, "openblocks:ropeladder[facing=south]"]}, {"tp": [0, 3, 2]}, {"look": [180, 0]}, {"break": [0, 3, 0]}, {"wait": 2}, {"expect_blocks": [0, 0, 0, 0, 3, 0, "openblocks:ropeladder", "==0"]}, {"wait": 15}, {"command": "execute at @s run tp @e[type=item,distance=..12] @s"}, {"wait": 15}, {"expect_item": ["openblocks:ropeladder", "==4"]}]}

## Resolution

### 2026-12-30T05:19:48Z · @conductor

Dropped items are fetched and counted; passes (run s1).
