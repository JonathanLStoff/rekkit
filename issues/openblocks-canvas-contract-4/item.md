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

# openblocks canvas contract: corrected steps for 'plain click rotates a cover, sneak click removes it'

The dropped item falls at the player's feet and is picked up, so the steps read it in the inventory. The rotation step also needs a click shorter than 0.2 s: a held button turns the cover again, as in the game. The expected behaviour is the same, but it has NOT passed as a whole with these steps yet, see the notes. Paste: {"name": "plain click rotates a cover, sneak click removes it", "for": ["canvas", "stencil"], "level": 3, "covers": ["plain click on a cover rotates it, sneak click removes it; any side with a cover drops its stencil when the block breaks"], "steps": [{"setblock": [0, 0, 0, "openblocks:canvas"]}, {"hold": "openblocks:stencil[custom_model_data={floats:[1.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[1.0f]}]", "on": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+1[^0-9]"]}, {"command": "clear @s openblocks:stencil"}, {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_data": [0, 0, 0, "rotation\\W+1[^0-9]"]}, {"key": "shift", "action": "down"}, {"wait": 5}, {"command": "clear @s openblocks:stencil"}, {"interact": [0, 0, 0]}, {"wait": 5}, {"key": "shift", "action": "up"}, {"expect_data": [0, 0, 0, "stencilsNorth\\W+size\\W+0[^0-9]"]}, {"tp": [0, 0, -1]}, {"wait": 30}, {"expect_item": ["openblocks:stencil", "==1"]}]}

## Resolution

### 2026-12-30T15:28:11Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
