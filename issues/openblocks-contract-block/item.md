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

# openblocks.contract/block_placer.json: replace 'water bucket empties into the target'

CHANGES WHAT IT EXPECTS: the bucket stays full. OpenModsFakePlayer.java:61 and 70 call only onItemUseFirst and onItemUse (func_77943_a); Minecraft 1.7.10's ItemBucket empties in onItemRightClick alone (from knowledge of 1.7.10; its source is not in the decompile), which nothing calls here. Paste: {"name": "a water bucket stays full: only a use on a block counts, and a bucket has none", "level": 4, "covers": ["uses the held stack as a survival player beside the target face would (level_use_item_on_block), in the order of OpenModsFakePlayer#tryPlaceItem: an event cancel or a DENY refuses, the item's own use follows; a bucket empties, a block item places its block, the returned stack replaces the slot"], "steps": [{"setblock": [0, 1, 0, "openblocks:block_placer[facing=down]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:water_bucket 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 10}, {"expect_block": [0, 0, 0, "air(?![a-z_])"]}, {"expect_container": [0, 1, 0, "minecraft:bucket", "==0"]}, {"expect_container": [0, 1, 0, "minecraft:water_bucket", "==1"]}]}

## Resolution

### 2026-12-30T09:31:10Z · @conductor

Checked in OpenModsFakePlayer.java:61-70: only the use on a block is called. Expectation changed, passes (wa1).
