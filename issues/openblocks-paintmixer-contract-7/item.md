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

# openblocks paintmixer contract: corrected steps for 'each dye slot takes one dye into its level, worth 1.0 each [b]'

'insert' of the harness writes into the first free slot without asking can_place_item, so the dye lands in the paint slot; after 'item replace' it says 'container is full'. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "each dye slot takes one dye into its level, worth 1.0 each [b]", "for": ["paintmixer"], "level": 3, "covers": ["six inventory slots: paint (a paint can with damage 0 or a milk bucket), reserved (nothing), and cyan, magenta, yellow, black dye slots", "each dye is worth 1.0 of its ink level; a level at or below 1.0 takes one dye from its slot per tick on the server"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with minecraft:cyan_dye 1"], "at": [0, 0, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.3 with minecraft:magenta_dye 1"], "at": [0, 0, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.4 with minecraft:yellow_dye 1"], "at": [0, 0, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.5 with minecraft:black_dye 1"], "at": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "lvlCyan\\W+1\\.0"]}, {"expect_data": [0, 0, 0, "lvlMagenta\\W+1\\.0"]}, {"expect_data": [0, 0, 0, "lvlYellow\\W+1\\.0"]}, {"expect_data": [0, 0, 0, "lvlBlack\\W+1\\.0"]}, {"expect_container": [0, 0, 0, "minecraft:cyan_dye", "==0"]}, {"expect_container": [0, 0, 0, "minecraft:magenta_dye", "==0"]}, {"expect_container": [0, 0, 0, "minecraft:yellow_dye", "==0"]}, {"expect_container": [0, 0, 0, "minecraft:black_dye", "==0"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
