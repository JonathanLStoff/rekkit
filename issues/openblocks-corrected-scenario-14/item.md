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

# openblocks: corrected scenario: the remainder of the pencil glasses (imaginary)

The crafter puts remainders into the chest under it with the result, so its own slots are empty when the scenario looks there; the data is now read from the chest. Passed in img5. Paste: {"name": "pencil glasses recipe leaves the pencil's remainder with uses 9.0 in the crafter [b]", "level": 4, "covers": ["crafting remainder is a copy with uses - 1 (null at 0) through crafting_remainder"], "steps": [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:imaginary[custom_data={Uses:10.0f,Mode:0b}] 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:paper 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "openblocks:pencil_glasses", "==1"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "Uses[^a-z]+9\\.0"}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Remainder read in the chest (imaginary); passes in im1/im2.
