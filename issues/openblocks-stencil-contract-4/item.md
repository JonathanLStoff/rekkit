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

# openblocks stencil contract: corrected steps for 'a stencil of pattern 2 used on a side that holds pattern 1 replaces it'

The harness player is creative after its setup, so nothing is used up: it needs 'gamemode survival @s'. The dropped item falls at the player's feet and is picked up, so the steps read it in the inventory. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "a stencil of pattern 2 used on a side that holds pattern 1 replaces it: STRIPES is the layer, BORDER drops as openblocks:stencil with damage 1", "level": 3, "covers": ["use on a canvas side puts the pattern on that side (replacing the same pattern returns false); the stack loses one; a use on a canvas returns true even when nothing changed"], "steps": [{"setblock": [0, 1, 0, "openblocks:canvas"]}, {"command": "gamemode survival @s"}, {"hold": "openblocks:stencil[custom_model_data={floats:[1.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[1.0f]}]", "on": [0, 1, 0]}, {"wait": 5}, {"hold": "openblocks:stencil[custom_model_data={floats:[2.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[2.0f]}]", "on": [0, 1, 0]}, {"wait": 5}, {"expect_data": [0, 1, 0, "stencilsNorth[\\s\\S]*stencil[^A-Za-z]+STRIPES"]}, {"tp": [0, 1, -1]}, {"wait": 30}, {"expect_item": ["openblocks:stencil", "==1"]}, {"ctl": ["inventory"], "expect": "floats[^0-9]+1(?![0-9])"}]}

## Resolution

### 2026-12-30T22:03:41Z · @conductor

The corrected steps are in the stencil contract word for word.
