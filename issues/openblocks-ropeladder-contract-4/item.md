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

# openblocks ropeladder contract: 3 in hand place 3 ropes and leave none

ItemOpenBlock.func_77648_a takes the placed block's own item only after afterBlockPlaced (its last line), so the loop's `stackSize <= 1` (BlockRopeLadder line 134) sees the placed one still in the stack: 3 items fill y 2, 1 and 0. The outline's 'when the stack would drop to 1' misleads the same way. Paste: {"steps": [{"command": "gamemode survival @s"}, {"setblock": [0, 2, -1, "minecraft:stone"]}, {"give": "openblocks:ropeladder", "count": 3}, {"tp": [0, 0, 2]}, {"look": [180, 0]}, {"use": "openblocks:ropeladder", "on": [0, 2, -1]}, {"wait": 10}, {"expect_blocks": [0, 0, 0, 0, 2, 0, "openblocks:ropeladder", "==3"]}, {"expect_item": ["openblocks:ropeladder", "==0"]}]}

## Resolution

### 2026-12-30T05:19:48Z · @conductor

Checked in the Java: ItemOpenBlock takes the placed item on its last line, after BlockRopeLadder has hung the others, so 3 in hand hang 3 and leave none; passes (run s1).
