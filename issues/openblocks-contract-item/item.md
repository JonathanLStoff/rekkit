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

# openblocks.contract/item_dropper.json: replace 'rising edge drops one item from the first non-empty slot, and only on the edge'

Only the text looked for: the game answers 'Test passed', never the item's name. Paste: {"name": "rising edge drops one item from the first non-empty slot, and only on the edge", "level": 3, "proves": ["repeat"], "covers": ["on a rising redstone edge (neighbor_changed, server) it drops one item from the first non-empty slot (slot 0 upward), splitting one from the stack", "the item is dropped one block below the dropper (a fake player at x + 0.5, y - 1.5, z + 0.5 looking down, OpenModsFakePlayer#dropItemAt), with zero motion; the eye offset of the drop: not checked"], "steps": [{"setblock": [0, 1, 0, "openblocks:item_dropper"]}, {"wait": 2}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with minecraft:cobblestone 3"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.5 with minecraft:dirt 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 10}, {"expect_container": [0, 1, 0, "minecraft:cobblestone", "==2"]}, {"expect_container": [0, 1, 0, "minecraft:dirt", "==1"]}, {"expect_entity": ["minecraft:item", "==1"], "radius": 3}, {"ctl": ["command", "execute if entity @e[type=item,distance=..6,nbt={Item:{id:\"minecraft:cobblestone\"}}]"], "expect": "passed"}, {"setblock": [0, 2, 0, "minecraft:stone"]}, {"wait": 10}, {"expect_container": [0, 1, 0, "minecraft:cobblestone", "==2"]}, {"setblock": [1, 1, 0, "minecraft:air"]}, {"wait": 5}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 10}, {"expect_container": [0, 1, 0, "minecraft:cobblestone", "==1"]}, {"expect_container": [0, 1, 0, "minecraft:dirt", "==1"]}]}

## Resolution

### 2026-12-30T09:31:09Z · @conductor

Text corrected; passes (wa1).
