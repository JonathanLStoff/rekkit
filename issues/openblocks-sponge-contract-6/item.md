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

# openblocks sponge contract: scenarios for a waterlogged block and for /setblock

Played and passed. Paste: [{"name": "sponge dries a waterlogged slab", "steps": [{"setblock": [2, 0, 0, "minecraft:oak_slab[type=bottom,waterlogged=true]"]}, {"use": "openblocks:sponge", "on": [0, -1, 0]}, {"wait": 3}, {"expect_block": [2, 0, 0, "oak_slab.*waterlogged[^a-z]+false"]}, {"expect_block": [0, 0, 0, "openblocks:sponge"]}]}, {"name": "sponge from a command waits", "area": [8, 8], "steps": [{"command": "gamerule random_tick_speed 0"}, {"build": [[3, 1, 0, "minecraft:stone"], [3, 0, 1, "minecraft:stone"], [3, 0, -1, "minecraft:stone"], [4, 0, 0, "minecraft:stone"], [2, 0, 0, "minecraft:stone"], [3, 0, 0, "minecraft:water"]]}, {"setblock": [0, 0, 0, "openblocks:sponge"]}, {"wait": 10}, {"expect_block": [3, 0, 0, "water(?![a-z_])"]}, {"command": "gamerule random_tick_speed 3"}]}]

## Resolution

### 2026-12-30T05:19:47Z · @conductor

Both scenarios added; pass (run s3).
