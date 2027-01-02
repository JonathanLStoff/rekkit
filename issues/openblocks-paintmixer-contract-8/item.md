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

# openblocks paintmixer contract: corrected steps for 'dye feeding stalls when the ink is full and goes on when the level dro'

'insert' of the harness writes into the first free slot without asking can_place_item, so the dye lands in the paint slot; after 'item replace' it says 'container is full'. The photos need a region, as the picker's own magenta is taken for a missing texture. The expected behaviour is the same, but it has NOT passed as a whole with these steps yet, see the notes. Paste: {"name": "dye feeding stalls when the ink is full and goes on when the level drops; photos of the cyan gauge at empty, full and half", "for": ["paintmixer"], "level": 3, "proves": ["gauge"], "covers": ["each dye is worth 1.0 of its ink level; a level at or below 1.0 takes one dye from its slot per tick on the server"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.2 with minecraft:cyan_dye 3"], "at": [0, 0, 0]}, {"wait": 3}, {"expect_data": [0, 0, 0, "lvlCyan\\W+2\\.0"]}, {"expect_container": [0, 0, 0, "minecraft:cyan_dye", "==1"]}, {"ctl": ["command", "data merge block {x} {y} {z} {lvlCyan:0.0f}"], "at": [0, 0, 0]}, {"wait": 1}, {"expect_data": [0, 0, 0, "lvlCyan\\W+1\\.0"]}, {"expect_container": [0, 0, 0, "minecraft:cyan_dye", "==0"]}, {"ctl": ["command", "data merge block {x} {y} {z} {lvlCyan:0.0f}"], "at": [0, 0, 0]}, {"interact": [0, 0, 0]}, {"wait": 10}, {"photo": "empty"}, {"ctl": ["command", "data merge block {x} {y} {z} {lvlCyan:2.0f}"], "at": [0, 0, 0]}, {"wait": 10}, {"expect_photo": {"name": "full", "diff_from": "empty", "gauge": [118, 80, 2, 14], "fill": 1, "grow": "up", "region": [0.55, 0.41, 0.58, 0.5]}}, {"ctl": ["command", "data merge block {x} {y} {z} {lvlCyan:1.0f}"], "at": [0, 0, 0]}, {"wait": 10}, {"expect_photo": {"name": "half", "diff_from": "empty", "gauge": [118, 80, 2, 14], "fill": 0.5, "grow": "up", "region": [0.55, 0.41, 0.58, 0.5]}}, {"ctl": ["close"]}]}

## Resolution

### 2026-12-30T15:28:13Z · @conductor

The check measured for a 166 pixel high window; with the mixer's size (176 x 200) both gauges pass in pq4.
