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

# openblocks paintmixer contract: corrected steps for 'each cyan dye is worth 1.0 of ink; three dyes are taken one a tick, th'

'insert' of the harness writes into the first free slot without asking can_place_item, so the dye lands in the paint slot; after 'item replace' it says 'container is full'. The single ticks cannot be hit by the harness either; the unit test 'dyes_become_ink_one_a_tick_up_to_two' has them. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "each cyan dye is worth 1.0 of ink; three dyes are taken one a tick, the level is 2.0 and one dye is left", "for": ["paintmixer"], "level": 3, "proves": ["repeat"], "covers": ["each dye is worth 1.0 of its ink level; a level at or below 1.0 takes one dye from its slot per tick on the server"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"setblock": [0, 1, 0, "minecraft:hopper[facing=down]"]}, {"insert": [0, 1, 0, "minecraft:cyan_dye", 3]}, {"wait": 80}, {"expect_data": [0, 0, 0, "lvlCyan\\W+2\\.0"]}, {"expect_container": [0, 0, 0, "minecraft:cyan_dye", "==1"]}, {"expect_container": [0, 1, 0, "minecraft:cyan_dye", "==0"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
