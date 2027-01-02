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

# openblocks.contract/item_dropper.json: replace 'the nine slots keep their stacks through a chunk reload, and nothing leaves without a signal'

Only the name: block_placer.json has a scenario of the same name, so every run with both says NOT A PASS. Paste: {"name": "the dropper's nine slots keep their stacks through a chunk reload, and nothing leaves without a signal", "level": 5, "covers": ["registered, tile entity with a 9-slot inventory, the mod's creative tab"], "steps": [{"setblock": [0, 1, 0, "openblocks:item_dropper"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:dirt 5"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.8 with minecraft:cobblestone 3"], "at": [0, 1, 0]}, {"reload_chunk": true}, {"expect_container": [0, 1, 0, "minecraft:dirt", "==5"]}, {"expect_container": [0, 1, 0, "minecraft:cobblestone", "==3"]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 10}, {"expect_container": [0, 1, 0, "minecraft:dirt", "==4"]}, {"expect_container": [0, 1, 0, "minecraft:cobblestone", "==3"]}]}

## Resolution

### 2026-12-30T09:31:10Z · @conductor

Renamed, so that both names are counted; passes (wa1).
