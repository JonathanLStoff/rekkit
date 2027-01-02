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

# openblocks.contract/block_placer.json: add 'a furnace looks away from the placer and a log lies along it'

New: UseItemAction.java:27-33 gives the look. Paste: {"name": "a furnace looks away from the placer and a log lies along it", "for": ["block_placer"], "level": 4, "covers": ["uses the held stack as a survival player beside the target face would (level_use_item_on_block), in the order of OpenModsFakePlayer#tryPlaceItem: an event cancel or a DENY refuses, the item's own use follows; a bucket empties, a block item places its block, the returned stack replaces the slot"], "steps": [{"setblock": [0, 1, 0, "openblocks:block_placer[facing=north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:furnace 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:oak_log 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with minecraft:water_bucket 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 10}, {"expect_block": [0, 1, -1, "furnace.*facing[^a-z]+north"]}, {"expect_container": [0, 1, 0, "minecraft:furnace", "==0"]}, {"setblock": [1, 1, 0, "minecraft:air"]}, {"setblock": [0, 1, -1, "minecraft:air"]}, {"wait": 5}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 10}, {"expect_block": [0, 1, -1, "oak_log.*axis[^a-z]+z"]}, {"setblock": [1, 1, 0, "minecraft:air"]}, {"setblock": [0, 1, -1, "minecraft:air"]}, {"wait": 5}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 10}, {"expect_block": [0, 1, -1, "air(?![a-z_])"]}, {"expect_container": [0, 1, 0, "minecraft:water_bucket", "==1"]}]}

## Resolution

### 2026-12-30T09:31:10Z · @conductor

Scenario added; passes (wa1).
