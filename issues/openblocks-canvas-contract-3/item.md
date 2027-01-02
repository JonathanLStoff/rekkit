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

# openblocks canvas contract: corrected steps for 'squeegee sneak removes every side: stencils drop and the block returns'

The harness player is creative after its setup, so nothing is used up: it needs 'gamemode survival @s'. The dropped item falls at the player's feet and is picked up, so the steps read it in the inventory. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "squeegee sneak removes every side: stencils drop and the block returns to stone", "for": ["canvas", "squeegee", "stencil"], "level": 3, "covers": ["removePaint drops the top stencil of each painted side as a stencil item and clears the side; when every side is clean the block returns to its painted block"], "steps": [{"setblock": [0, 0, 0, "minecraft:stone"]}, {"command": "gamemode survival @s"}, {"hold": "openblocks:paint_brush[custom_data={color:16777215}]"}, {"use": "openblocks:paint_brush[custom_data={color:16777215}]", "on": [0, 0, 0]}, {"wait": 5}, {"hold": "openblocks:stencil[custom_model_data={floats:[1.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[1.0f]}]", "on": [0, 0, 0]}, {"wait": 5}, {"hold": "openblocks:squeegee"}, {"key": "shift", "action": "down"}, {"wait": 5}, {"use": "openblocks:squeegee", "on": [0, 0, 0]}, {"wait": 5}, {"key": "shift", "action": "up"}, {"expect_blocks": [0, 0, 0, 0, 0, 0, "minecraft:stone", "==1"]}, {"tp": [0, 0, -1]}, {"wait": 30}, {"expect_item": ["openblocks:stencil", "==1"]}, {"ctl": ["inventory"], "expect": "floats[^0-9]+1(?![0-9])"}]}

## Resolution

### 2026-12-30T15:28:11Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
