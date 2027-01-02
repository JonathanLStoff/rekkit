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

# openblocks: sneaking squeegee scenario races with the player

The same race. Not played: needs the stencil item. Paste: {"name": "sneaking with a squeegee on a canvas clears all six colours and drops the north stencil (pattern 2)", "level": 3, "covers": ["use on a canvas removes the paint from the clicked side, or from all six sides when sneaking; plays openblocks:squeegee.use"], "steps": [{"setblock": [0, 1, 0, "openblocks:canvas"]}, {"ctl": ["command", "data merge block {x} {y} {z} {baseColors:[I;16711680,65280,255,16776960,65535,16711935]}"], "at": [0, 1, 0]}, {"hold": "openblocks:stencil[custom_model_data={floats:[2.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[2.0f]}]", "on": [0, 1, 0]}, {"wait": 5}, {"expect_data": [0, 1, 0, "stencilsNorth[\\s\\S]*size[^0-9]+1(?![0-9])"]}, {"hold": "openblocks:squeegee"}, {"key": "shift", "action": "down"}, {"wait": 5}, {"use": "openblocks:squeegee", "on": [0, 1, 0]}, {"wait": 5}, {"key": "shift", "action": "up"}, {"expect_data": [0, 1, 0, "stencilsNorth[\\s\\S]*size[^0-9]+0(?![0-9])"]}, {"expect_data": [0, 1, 0, "baseColors[\\s\\S]*16777215\\W+16777215\\W+16777215\\W+16777215\\W+16777215\\W+16777215"]}, {"tp": [0, 0, -1]}, {"wait": 10}, {"expect_item": ["openblocks:stencil", "==1"]}, {"ctl": ["inventory"], "expect": "floats[^0-9]+2(?![0-9])"}]}

## Resolution

### 2026-12-30T15:28:14Z · @conductor

Passes in pq1 to pq4.
