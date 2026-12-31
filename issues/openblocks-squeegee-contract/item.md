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

# openblocks squeegee contract: corrected steps for 'a squeegee on a canvas's north side removes that side's stencil (it dr'

The harness player is creative after its setup, so nothing is used up: it needs 'gamemode survival @s'. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "a squeegee on a canvas's north side removes that side's stencil (it drops, size 0) and its colour (white), the other five colours stay, the squeegee is kept", "level": 2, "covers": ["use on a canvas removes the paint from the clicked side, or from all six sides when sneaking; plays openblocks:squeegee.use"], "steps": [{"setblock": [0, 1, 0, "openblocks:canvas"]}, {"command": "gamemode survival @s"}, {"ctl": ["command", "data merge block {x} {y} {z} {baseColors:[I;16711680,65280,255,16776960,65535,16711935]}"], "at": [0, 1, 0]}, {"hold": "openblocks:stencil[custom_model_data={floats:[1.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[1.0f]}]", "on": [0, 1, 0]}, {"wait": 5}, {"expect_data": [0, 1, 0, "stencilsNorth[\\s\\S]*size[^0-9]+1(?![0-9])"]}, {"hold": "openblocks:squeegee"}, {"use": "openblocks:squeegee", "on": [0, 1, 0]}, {"wait": 5}, {"expect_data": [0, 1, 0, "stencilsNorth[\\s\\S]*size[^0-9]+0(?![0-9])"]}, {"expect_data": [0, 1, 0, "baseColors[\\s\\S]*16711680\\W+65280\\W+16777215\\W+16776960\\W+65535\\W+16711935"]}, {"expect_item": ["openblocks:squeegee", "==1"]}, {"tp": [0, 0, -1]}, {"wait": 10}, {"expect_item": ["openblocks:stencil", "==1"]}, {"ctl": ["inventory"], "expect": "floats[^0-9]+1(?![0-9])"}]}

## Resolution

### 2026-12-30T15:28:11Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
