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

# openblocks: canvasglass squeegee scenario races with the player

The stencil falls in front of the player, who picks it up after 10 ticks; count it in the inventory. Needs the stencil item. Played with a temporary one, passes. Paste: {"name": "a glass canvas keeps layers and a squeegee clears its side [b]", "for": ["canvasglass", "squeegee"], "level": 3, "covers": ["same block entity and rules as the canvas (see canvas)"], "steps": [{"setblock": [0, 0, 0, "openblocks:canvasglass"]}, {"ctl": ["command", "data merge block {x} {y} {z} {stencilsNorth:{size:1,layer_0:{color:16777215,rotation:0b,stencil:\"BORDER\",hasStencilCover:1b}}}"], "at": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+1[^0-9]"]}, {"hold": "openblocks:squeegee"}, {"use": "openblocks:squeegee", "on": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+0[^0-9]"]}, {"tp": [0, 0, -1]}, {"wait": 10}, {"expect_item": ["openblocks:stencil", "==1"]}]}

## Resolution

### 2026-12-30T15:28:14Z · @conductor

Passes in pq1 to pq4.
