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

# openblocks sponge contract: 'clears water in its 7x7x7 cube' cannot pass, water flows back and the sponge stands elsewhere

The click on [0,0,0] hits its north face, so the sponge goes to z -1, and the sources left at distance 4 refill the cells within 5 ticks (in the original too). With the game frozen both cubes are exact; this also replaces 'clears the corner of its cube ... [b]', which fails for the same flow. Paste: {"area": [8, 8, 6], "steps": [{"command": "tick freeze"}, {"setblock": [3, 0, 0, "minecraft:water"]}, {"setblock": [4, 0, 0, "minecraft:water"]}, {"setblock": [0, 3, 0, "minecraft:water"]}, {"setblock": [0, 4, 0, "minecraft:water"]}, {"setblock": [0, 0, 3, "minecraft:water"]}, {"setblock": [0, 0, 4, "minecraft:water"]}, {"setblock": [3, 3, 3, "minecraft:water"]}, {"setblock": [4, 3, 3, "minecraft:water"]}, {"use": "openblocks:sponge", "on": [0, -1, 0]}, {"expect_block": [3, 0, 0, "air(?![a-z_])"]}, {"expect_block": [0, 3, 0, "air(?![a-z_])"]}, {"expect_block": [0, 0, 3, "air(?![a-z_])"]}, {"expect_block": [3, 3, 3, "air(?![a-z_])"]}, {"expect_block": [4, 0, 0, "water(?![a-z_])"]}, {"expect_block": [0, 4, 0, "water(?![a-z_])"]}, {"expect_block": [0, 0, 4, "water(?![a-z_])"]}, {"expect_block": [4, 3, 3, "water(?![a-z_])"]}, {"expect_block": [0, 0, 0, "openblocks:sponge(?![a-z_])"]}, {"setblock": [4, 0, 0, "minecraft:air"]}, {"setblock": [0, 4, 0, "minecraft:air"]}, {"setblock": [0, 0, 4, "minecraft:air"]}, {"setblock": [4, 3, 3, "minecraft:air"]}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T05:19:47Z · @conductor

Played frozen, cube and corners in one scenario; passes (run s3). The corner scenario is merged into it with its covered attribute.
