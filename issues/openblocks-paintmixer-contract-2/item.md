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

# openblocks paintmixer contract: corrected steps for 'paint slot takes a full paint can, refuses a half can, and takes milk'

'item replace' puts anything into any slot. A hopper asks the slot. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "paint slot takes a full paint can, refuses a half can, and takes milk", "for": ["paintmixer", "paintcan"], "level": 3, "covers": ["six inventory slots: paint (a paint can with damage 0 or a milk bucket), reserved (nothing), and cyan, magenta, yellow, black dye slots"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:paintcan[custom_data={color:255,amount:30}] 1"], "at": [0, 0, 0]}, {"wait": 3}, {"expect_container": [0, 0, 0, "openblocks:paintcan", "==1"]}, {"setblock": [1, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"setblock": [1, 1, 0, "minecraft:hopper[facing=down]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:paintcan[custom_data={color:255,amount:15}] 1"], "at": [1, 1, 0]}, {"wait": 30}, {"wait": 3}, {"expect_container": [1, 0, 0, "openblocks:paintcan", "==0"]}, {"expect_container": [1, 1, 0, "openblocks:paintcan", "==1"]}, {"setblock": [2, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:milk_bucket 1"], "at": [2, 0, 0]}, {"wait": 3}, {"expect_container": [2, 0, 0, "minecraft:milk_bucket", "==1"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
