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

# openblocks paintmixer contract: corrected steps for 'Mix with a missing magenta dye resets; the yellow dye already taken st'

'insert' of the harness writes into the first free slot without asking can_place_item, so the dye lands in the paint slot; after 'item replace' it says 'container is full'. A changed slot also gives an idle mixer the colour of its can (TileEntityPaintMixer.onInventoryChanged), so the steps set red again after each dye. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "Mix with a missing magenta dye resets; the yellow dye already taken stays as ink; Mix pressed again after the dye arrives finishes [b]", "for": ["paintmixer", "paintcan"], "level": 3, "covers": ["a mix starts from the GUI's Mix button and runs 300 ticks; a missing paint input or missing ink resets the progress; dyes already taken (cyan, yellow, magenta, black in that order, one each when its level is too low) stay as ink in the levels"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with openblocks:paintcan[custom_data={color:65280,amount:30}] 1"], "at": [0, 0, 0]}, {"wait": 2}, {"ctl": ["command", "data merge block {x} {y} {z} {color:16711680,lvlCyan:0.0f,lvlMagenta:0.0f,lvlYellow:0.0f,lvlBlack:0.0f}"], "at": [0, 0, 0]}, {"wait": 2}, {"ctl": ["command", "item replace block {x} {y} {z} container.4 with minecraft:yellow_dye 1"], "at": [0, 0, 0]}, {"wait": 2}, {"ctl": ["command", "data merge block {x} {y} {z} {color:16711680}"], "at": [0, 0, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "lvlYellow\\W+1\\.0"]}, {"expect_container": [0, 0, 0, "minecraft:yellow_dye", "==0"]}, {"interact": [0, 0, 0]}, {"wait": 2}, {"ctl": ["screen"], "expect": "\"screen\"\\W+(container|station|mod|book)\\b"}, {"click_at": [140, 63], "size": [176, 200]}, {"wait": 10}, {"expect_data": [0, 0, 0, "progress\\W+0(?![0-9])"]}, {"expect_data": [0, 0, 0, "canColor\\W+65280(?![0-9])"]}, {"expect_data": [0, 0, 0, "lvlYellow\\W+1\\.0"]}, {"expect_data": [0, 0, 0, "lvlMagenta\\W+0\\.0"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.3 with minecraft:magenta_dye 1"], "at": [0, 0, 0]}, {"wait": 2}, {"ctl": ["command", "data merge block {x} {y} {z} {color:16711680}"], "at": [0, 0, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "lvlMagenta\\W+1\\.0"]}, {"expect_container": [0, 0, 0, "minecraft:magenta_dye", "==0"]}, {"click_at": [140, 63], "size": [176, 200]}, {"wait": 60}, {"expect_data": [0, 0, 0, "canColor\\W+65280(?![0-9])"]}, {"wait": 320}, {"expect_data": [0, 0, 0, "canColor\\W+16711680(?![0-9])"]}, {"expect_data": [0, 0, 0, "lvlYellow\\W+0\\.0"]}, {"expect_data": [0, 0, 0, "lvlMagenta\\W+0\\.0"]}, {"ctl": ["close"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
