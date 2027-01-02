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

# openblocks contract trophy.json: correct the steps of 'a mooshroom trophy click grows brown mushrooms in the 8 cells around it, then waits out its cooldown of 100'

What is expected changes: the steps expect 8 mushrooms on stone in the open, but MooshroomBehavior.java:17 asks canPlaceBlockAt, which in 1.7.10 needs light below 13 except on mycelium or podzol (from knowledge of 1.7.10; its source is not in the decompiled folders). The cooldown range was too narrow too. Proved in run trophy-fix3. Paste: {"name": "a mooshroom trophy click grows brown mushrooms in the 8 cells around it, then waits out its cooldown of 100", "steps": [{"setblock": [-1, -1, -1, "minecraft:mycelium"]}, {"setblock": [-1, -1, 0, "minecraft:mycelium"]}, {"setblock": [-1, -1, 1, "minecraft:mycelium"]}, {"setblock": [0, -1, -1, "minecraft:mycelium"]}, {"setblock": [0, -1, 0, "minecraft:mycelium"]}, {"setblock": [0, -1, 1, "minecraft:mycelium"]}, {"setblock": [1, -1, -1, "minecraft:mycelium"]}, {"setblock": [1, -1, 0, "minecraft:mycelium"]}, {"setblock": [1, -1, 1, "minecraft:mycelium"]}, {"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:21}"], "at": [0, 0, 0]}, {"wait": 3}, {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_blocks": [-1, 0, -1, 1, 0, 1, "minecraft:brown_mushroom", "==8"]}, {"expect_data": [0, 0, 0, "cooldown\\W+([2-9]\\d|100)(?![0-9])"]}, {"remove": [1, 0, 0]}, {"ctl": ["command", "data merge block {x} {y} {z} {cooldown:500}"], "at": [0, 0, 0]}, {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_block": [1, 0, 0, "air(?![a-z_])"]}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

MooshroomBehavior.java:17 asks canPlaceBlockAt; expectation changed to mycelium; passes (ta1).
