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

# openblocks canvas contract: corrected steps for 'a sneak brush on a covered side moves the cover up, colours the layer '

The saved layer has hasStencilCover before color, so the pattern must allow other keys between them. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "a sneak brush on a covered side moves the cover up, colours the layer under it, and sets the other sides' base colour", "for": ["canvas", "paint_brush", "stencil"], "level": 3, "covers": ["per side it stores a stack of layers; each layer has a colour, a rotation (0 to 3) and an optional stencil cover on top", "applyPaint on a side with a cover moves the cover to a new top layer and colours the layer under it; otherwise the side's layers are cleared and the base colour is set"], "steps": [{"setblock": [0, 0, 0, "minecraft:stone"]}, {"hold": "openblocks:paint_brush[custom_data={color:16777215}]"}, {"use": "openblocks:paint_brush[custom_data={color:16777215}]", "on": [0, 0, 0]}, {"wait": 5}, {"hold": "openblocks:stencil[custom_model_data={floats:[1.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[1.0f]}]", "on": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+1[^0-9]"]}, {"hold": "openblocks:paint_brush[custom_data={color:255}]"}, {"key": "shift", "action": "down"}, {"wait": 5}, {"use": "openblocks:paint_brush[custom_data={color:255}]", "on": [0, 0, 0]}, {"wait": 5}, {"key": "shift", "action": "up"}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+2[^0-9]"]}, {"expect_data": [0, 0, 0, "layer_0[^}]*color\\W+255[^0-9]"]}, {"expect_data": [0, 0, 0, "baseColors[^0-9-]*255[^0-9-]+255[^0-9-]+16777215[^0-9-]+255[^0-9]"]}]}

## Resolution

### 2026-12-30T15:28:11Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
