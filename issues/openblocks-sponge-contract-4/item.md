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

# openblocks sponge contract: the scheduled-tick scenario counts ticks across setblock steps

The six setblocks after the placing take 30 ticks, so the first tick at 100 to 104 comes before the first look. Paste: {"area": [8, 8], "steps": [{"command": "gamerule random_tick_speed 0"}, {"command": "tick freeze"}, {"use": "openblocks:sponge", "on": [0, -1, 0]}, {"build": [[2, 0, 0, "minecraft:stone"], [4, 0, 0, "minecraft:stone"], [3, 0, -1, "minecraft:stone"], [3, 0, 1, "minecraft:stone"], [3, 1, 0, "minecraft:stone"], [3, 0, 0, "minecraft:water"]]}, {"command": "tick step 98"}, {"expect_block": [3, 0, 0, "water(?![a-z_])"]}, {"command": "tick step 7"}, {"expect_block": [3, 0, 0, "air(?![a-z_])"]}, {"setblock": [3, 0, 0, "minecraft:water"]}, {"command": "tick step 91"}, {"expect_block": [3, 0, 0, "water(?![a-z_])"]}, {"command": "tick step 14"}, {"expect_block": [3, 0, 0, "air(?![a-z_])"]}, {"command": "tick unfreeze"}, {"command": "gamerule random_tick_speed 3"}]}

## Resolution

### 2026-12-30T05:19:47Z · @conductor

Exact ticks in a frozen game; passes (run s3).
