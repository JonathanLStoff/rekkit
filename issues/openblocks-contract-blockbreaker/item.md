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

# openblocks.contract/blockbreaker.json: replace 'rising edge breaks the target once and again on the next rising edge'

CHANGES WHAT IT EXPECTS, the last count from 3 to 4: five stones, one broken, one put back (five again), one broken = four. TileEntityBlockBreaker.java:60-69 breaks one block a trigger. Paste: {"name": "rising edge breaks the target once and again on the next rising edge", "level": 3, "proves": ["repeat"], "covers": ["every neighbour update while it has a redstone signal (neighbor_changed, server; no edge check) breaks the target once, so a breaker that stays powered breaks each block put before it; losing the signal does nothing; the active texture shows for 5 ticks after a trigger"], "steps": [{"setblock": [0, 2, 0, "openblocks:blockbreaker[facing=down]"]}, {"setblock": [0, 3, 0, "minecraft:stone"]}, {"setblock": [0, 1, 0, "minecraft:stone"]}, {"setblock": [1, 2, 0, "minecraft:stone"]}, {"setblock": [-1, 2, 0, "minecraft:stone"]}, {"setblock": [0, 2, -1, "minecraft:stone"]}, {"wait": 5}, {"expect_blocks": [-1, 1, -1, 1, 3, 1, "minecraft:stone", "==5"]}, {"setblock": [0, 2, 1, "minecraft:redstone_block"]}, {"wait": 40}, {"expect_blocks": [-1, 1, -1, 1, 3, 1, "minecraft:stone", "==4"]}, {"setblock": [0, 2, 1, "minecraft:air"]}, {"wait": 10}, {"setblock": [0, 1, 0, "minecraft:stone"]}, {"wait": 5}, {"expect_blocks": [-1, 1, -1, 1, 3, 1, "minecraft:stone", "==5"]}, {"setblock": [0, 2, 1, "minecraft:redstone_block"]}, {"wait": 40}, {"expect_blocks": [-1, 1, -1, 1, 3, 1, "minecraft:stone", "==4"]}, {"expect_block": [0, 1, 0, "air(?![a-z_])"]}]}

## Resolution

### 2026-12-30T09:31:35Z · @conductor

Sum corrected (five stones, one broken, one put back, one broken = four); passes (wa1).
