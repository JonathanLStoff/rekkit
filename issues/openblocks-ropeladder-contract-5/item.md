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

# openblocks ropeladder contract: in the infinite scenario the player falls and clicks the block's underside

tp to y 5 falls to the floor; the harness then clicks the face `down`, which takes no rope. Paste: {"area": [6, 6, 9], "steps": [{"settings": {"ladder.infiniteMode": true}}, {"setblock": [0, 5, -1, "minecraft:stone"]}, {"give": "openblocks:ropeladder", "count": 1}, {"command": "attribute @s minecraft:gravity base set 0"}, {"tp": [0, 4, 2]}, {"look": [180, 0]}, {"use": "openblocks:ropeladder", "on": [0, 5, -1]}, {"wait": 10}, {"expect_blocks": [0, 0, 0, 0, 5, 0, "openblocks:ropeladder", "==6"]}, {"expect_block": [0, -1, 0, "minecraft:stone"]}, {"command": "attribute @s minecraft:gravity base set 0.08"}, {"settings": {"ladder.infiniteMode": false}}]}

## Resolution

### 2026-12-30T05:19:48Z · @conductor

The player hangs in the air so the click hits the wall; passes (run s1).
