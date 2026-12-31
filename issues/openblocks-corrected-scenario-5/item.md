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

# openblocks: corrected scenario: mixing crayons

The crafter puts remainders into the chest under it with the result, so its own slots are empty when the scenario looks there; the data is now read from the chest. The chest then holds three pencils, not one. Passed in img10. Paste: {"name": "two crayons mixed in the crafter: one crayon whose Color is the average (127,0,127 = 8323199) with 1.8 uses; each input keeps a remainder of 9.0 uses [b]", "level": 4, "covers": ["crafting remainder is a copy with uses - 1 (null at 0) through crafting_remainder"], "steps": [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:imaginary[custom_data={Color:16711680,Uses:10.0f}] 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with openblocks:imaginary[custom_data={Color:255,Uses:10.0f}] 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "openblocks:imaginary", "==3"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "Uses[^a-z]+1\\.8"}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "Color[^a-z]+8323199"}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "(?=[\\s\\S]*(Uses\\W+9\\.0f?\\W+Color\\W+16711680|Color\\W+16711680\\W+Uses\\W+9\\.0))[\\s\\S]*(Uses\\W+9\\.0f?\\W+Color\\W+255\\b|Color\\W+255\\W+Uses\\W+9\\.0)"}]}

## Resolution

### 2026-12-30T12:20:41Z · @conductor

Steps pasted into imaginary (mixed crayon and remainders read in the chest); passes in im1/im2.
