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

# openblocks: canvas scenario "drops the stencil of every covered side" races with the player

The same race. It passed in tt6 and tt17 as written; this form was not played, the same steps passed in my own scenario. Paste: {"name": "breaking a canvas drops the stencil of every covered side [b]", "for": ["canvas", "stencil"], "level": 3, "covers": ["plain click on a cover rotates it, sneak click removes it; any side with a cover drops its stencil when the block breaks"], "steps": [{"setblock": [0, 0, 0, "openblocks:canvas"]}, {"ctl": ["command", "data merge block {x} {y} {z} {stencilsNorth:{size:1,layer_0:{color:16777215,rotation:0b,stencil:\"BORDER\",hasStencilCover:1b}},stencilsSouth:{size:1,layer_0:{color:16777215,rotation:0b,stencil:\"STRIPES\",hasStencilCover:1b}}}"], "at": [0, 0, 0]}, {"wait": 5}, {"command": "gamemode spectator"}, {"ctl": ["command", "setblock {x} {y} {z} minecraft:air destroy"], "at": [0, 0, 0]}, {"wait": 5}, {"expect_entity": ["minecraft:item", ">=2"], "radius": 3}, {"command": "gamemode creative"}]}

## Resolution

### 2026-12-30T15:28:14Z · @conductor

Passes in pq1 to pq4 with the stencil item.
