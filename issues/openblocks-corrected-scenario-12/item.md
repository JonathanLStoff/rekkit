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

# openblocks: corrected scenario: the stairs face the player

The player had turned east to reach the third block; the stairs are now placed first, straight ahead. Passed in img5. Paste: {"name": "panel, half panel and stairs modes place their shapes; stairs face the player [b]", "level": 1, "covers": ["block state shape (block, panel, half_panel, stairs), facing (stairs), view (normal, solid_only, ghost): 21 states"], "steps": [{"hold": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:3b}]"}, {"use": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:3b}]", "on": [0, -1, 2]}, {"wait": 2}, {"expect_block": [0, 0, 2, "shape[^a-z]+stairs"]}, {"expect_block": [0, 0, 2, "facing[^a-z]+south"]}, {"hold": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:1b}]"}, {"use": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:1b}]", "on": [1, -1, 0]}, {"wait": 2}, {"expect_block": [1, 0, 0, "shape[^a-z]+panel"]}, {"hold": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:2b}]"}, {"use": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:2b}]", "on": [2, -1, 0]}, {"wait": 2}, {"expect_block": [2, 0, 0, "shape[^a-z]+half_panel"]}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

The stairs are placed first, straight ahead; passes in im1/im2.
