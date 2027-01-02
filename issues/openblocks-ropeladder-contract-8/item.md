---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks ropeladder contract: scenarios for the hanging column, the floor and water

All played and passed. Paste: [{"name": "rope chain hanging in the air drops every one", "steps": [{"setblock": [0, 3, -1, "minecraft:stone"]}, {"setblock": [0, 3, 0, "openblocks:ropeladder[facing=south]"]}, {"setblock": [0, 2, 0, "openblocks:ropeladder[facing=south]"]}, {"setblock": [0, 1, 0, "openblocks:ropeladder[facing=south]"]}, {"setblock": [0, 0, 0, "openblocks:ropeladder[facing=south]"]}, {"tp": [3, 0, 3]}, {"setblock": [0, 3, 0, "minecraft:air"]}, {"wait": 20}, {"expect_blocks": [0, 0, 0, 0, 3, 0, "openblocks:ropeladder", "==0"]}, {"tp": [0, 0, 0]}, {"wait": 15}, {"command": "execute at @s run tp @e[type=item,distance=..12] @s"}, {"wait": 15}, {"expect_item": ["openblocks:ropeladder", "==3"]}]}, {"name": "rope top face", "steps": [{"use": "openblocks:ropeladder", "on": [0, -1, 0]}, {"wait": 5}, {"expect_blocks": [0, 0, 0, 0, 0, 0, "openblocks:ropeladder", "==0"]}]}, {"name": "rope washed away", "area": [8, 8], "steps": [{"setblock": [0, 0, -1, "minecraft:stone"]}, {"setblock": [0, 0, 0, "openblocks:ropeladder[facing=south]"]}, {"tp": [3, 0, 3]}, {"setblock": [0, 1, 0, "minecraft:water"]}, {"wait": 3}, {"ctl": ["command", "execute at @s as @e[type=item,distance=..6] run data get entity @s Item"], "expect": "count: 1, id: .{1,3}openblocks:ropeladder"}, {"expect_blocks": [0, 0, 0, 0, 0, 0, "openblocks:ropeladder", "==0"]}, {"setblock": [0, 1, 0, "minecraft:air"]}, {"wait": 40}]}]

## Resolution

### 2026-12-30T05:19:48Z · @conductor

Three scenarios added; pass (run s3).
