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

# openblocks: canvas scenario "over a chunk reload" expects another print order

color is not the first key of a layer in the reply. Only the two patterns change. Played, passes. Paste: {"name": "layers keep their colour, rotation and cover over a chunk reload [b]", "for": ["canvas"], "level": 5, "covers": ["per side it stores a stack of layers; each layer has a colour, a rotation (0 to 3) and an optional stencil cover on top"], "steps": [{"setblock": [0, 0, 0, "openblocks:canvas"]}, {"ctl": ["command", "data merge block {x} {y} {z} {stencilsNorth:{size:2,layer_0:{color:255,rotation:2b,stencil:\"BORDER\",hasStencilCover:0b},layer_1:{color:16711680,rotation:1b,stencil:\"STRIPES\",hasStencilCover:1b}}}"], "at": [0, 0, 0]}, {"wait": 5}, {"reload_chunk": true}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+2[^0-9]"]}, {"expect_data": [0, 0, 0, "layer_0\\W[^}]*color\\W+255[^0-9]"]}, {"expect_data": [0, 0, 0, "layer_1\\W[^}]*color\\W+16711680[^0-9]"]}, {"expect_data": [0, 0, 0, "rotation\\W+2[^0-9]"]}, {"expect_data": [0, 0, 0, "STRIPES"]}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Patterns pasted; passes in pa1/pa2.
