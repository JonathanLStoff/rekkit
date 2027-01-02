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

# openblocks: corrected scenario: red crayon glasses

The crafter puts remainders into the chest under it with the result, so its own slots are empty when the scenario looks there; the data is now read from the chest. Passed in img5. Paste: {"name": "a red crayon and paper make crayon glasses of Color red; the crayon is left with 9 uses", "level": 4, "covers": ["recipe: paper and one imaginary item with uses >= 1 (a pencil gives Color 0): crayon_glasses_recipe"], "steps": [{"setblock": [0, 0, 0, "minecraft:chest"]}, {"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:imaginary[custom_data={Uses:10,Color:11743532}] 1"], "at": [0, 1, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:paper 1"], "at": [0, 1, 0]}, {"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_container": [0, 0, 0, "openblocks:crayon_glasses", "==1"]}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "crayon_glasses[\\s\\S]*Color[^0-9]+11743532|Color[^0-9]+11743532(?![0-9])[^U]*crayon_glasses"}, {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": "Uses[^0-9]+9(?![0-9])"}]}

## Resolution

### 2026-12-30T12:20:41Z · @conductor

Steps pasted into crayon_glasses (remainder read in the chest); passes in im3/im4.
