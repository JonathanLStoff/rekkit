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

# openblocks: corrected scenario: falling through a crayon block

It compares $player_y (the saved whole-world number was read wrong: 51512) with $sy; the position is now read from the state. What it expects is unchanged. Passed in img5. Paste: {"name": "a normal crayon block is not solid without glasses: the player drops through it to the floor (the ordinary collision is empty)", "level": 3, "covers": ["shapes per player come from outline_context_shapes.player and collision_context_shapes.player (view normal); ordinary shape and collision empty"], "steps": [{"state": "position.1", "save": "sy"}, {"hold": "openblocks:imaginary[custom_data={Color:16711680,Uses:10.0f}]"}, {"use": "openblocks:imaginary[custom_data={Color:16711680,Uses:10.0f}]", "on": [0, -1, 0]}, {"wait": 3}, {"tp": [0, 3, 0]}, {"wait": 60}, {"state": "position.1", "save": "py"}, {"expect_value": "($py - $sy) < 0.5"}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Position read from the state; passes in im1/im2.
