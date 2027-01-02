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

# openblocks paintmixer contract: corrected steps for 'the ink filling stops without dye and goes on by itself when a hopper '

'insert' of the harness writes into the first free slot without asking can_place_item, so the dye lands in the paint slot; after 'item replace' it says 'container is full'. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "the ink filling stops without dye and goes on by itself when a hopper above brings one", "level": 3, "proves": ["stall"], "covers": ["each dye is worth 1.0 of its ink level; a level at or below 1.0 takes one dye from its slot per tick on the server"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with minecraft:cyan_dye 1"], "at": [0, 0, 0]}, {"wait": 20}, {"expect_data": [0, 0, 0, "lvlCyan\\W+1\\.0"]}, {"expect_container": [0, 0, 0, "minecraft:cyan_dye", "==0"]}, {"setblock": [0, 1, 0, "minecraft:hopper[facing=down]"]}, {"insert": [0, 1, 0, "minecraft:cyan_dye", 1]}, {"wait": 30}, {"expect_data": [0, 0, 0, "lvlCyan\\W+2\\.0"]}, {"expect_container": [0, 1, 0, "minecraft:cyan_dye", "==0"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
