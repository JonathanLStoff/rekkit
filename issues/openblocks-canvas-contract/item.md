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

# openblocks canvas contract: corrected steps for 'using a stencil on a side with the same stencil changes nothing; anoth'

The harness player is creative after its setup, so nothing is used up: it needs 'gamemode survival @s'. The dropped item falls at the player's feet and is picked up, so the steps read it in the inventory. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "using a stencil on a side with the same stencil changes nothing; another stencil drops the old one and takes the new", "for": ["canvas", "stencil"], "level": 3, "covers": ["useStencil on a side with a cover returns false for the same stencil, else drops the old stencil and takes the new one; with no cover pushes a new one"], "steps": [{"setblock": [0, 0, 0, "openblocks:canvas"]}, {"command": "gamemode survival @s"}, {"hold": "openblocks:stencil[custom_model_data={floats:[1.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[1.0f]}]", "on": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+1[^0-9]"]}, {"hold": "openblocks:stencil[custom_model_data={floats:[1.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[1.0f]}]", "on": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+1[^0-9]"]}, {"command": "clear @s"}, {"hold": "openblocks:stencil[custom_model_data={floats:[2.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[2.0f]}]", "on": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+1[^0-9]"]}, {"expect_data": [0, 0, 0, "STRIPES"]}, {"tp": [0, 0, -1]}, {"wait": 30}, {"expect_item": ["openblocks:stencil", "==1"]}, {"ctl": ["inventory"], "expect": "floats[^0-9]+1(?![0-9])"}]}

## Resolution

### 2026-12-30T15:28:11Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
