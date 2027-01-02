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

# openblocks stencil contract: corrected steps for 'item use: a stencil held and used on a canvas side is used up (the sta'

The harness player is creative after its setup, so nothing is used up: it needs 'gamemode survival @s'. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "item use: a stencil held and used on a canvas side is used up (the stack loses one) and the side's size goes to 1", "level": 2, "covers": ["use on a canvas side puts the pattern on that side (replacing the same pattern returns false); the stack loses one; a use on a canvas returns true even when nothing changed"], "steps": [{"setblock": [0, 1, 0, "openblocks:canvas"]}, {"command": "gamemode survival @s"}, {"hold": "openblocks:stencil[custom_model_data={floats:[4.0f]}]"}, {"use": "openblocks:stencil[custom_model_data={floats:[4.0f]}]", "on": [0, 1, 0]}, {"wait": 5}, {"expect_data": [0, 1, 0, "stencilsNorth[\\s\\S]*size[^0-9]+1(?![0-9])"]}, {"expect_item": ["openblocks:stencil", "==0"]}]}

## Resolution

### 2026-12-30T15:28:10Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
