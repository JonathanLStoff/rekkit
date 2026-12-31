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

# openblocks: corrected scenario: six inverted blocks

The first block hides the next place; the places are now used from far to near. Passed in img5. Paste: {"name": "an inverted block costs 1.5: six placements in survival leave 1.0 uses and the seventh is refused", "level": 3, "covers": ["placing needs uses >= cost; uses fall by cost outside creative; at 0 the stack goes to size 0"], "steps": [{"command": "gamemode survival"}, {"hold": "openblocks:imaginary[custom_data={Mode:4b,Uses:10.0f}]"}, {"use": "openblocks:imaginary[custom_data={Mode:4b,Uses:10.0f}]", "on": [-1, -1, 2], "face": "up"}, {"wait": 3}, {"use": "openblocks:imaginary", "on": [0, -1, 2], "face": "up"}, {"wait": 3}, {"use": "openblocks:imaginary", "on": [1, -1, 2], "face": "up"}, {"wait": 3}, {"use": "openblocks:imaginary", "on": [-1, -1, 1], "face": "up"}, {"wait": 3}, {"use": "openblocks:imaginary", "on": [0, -1, 1], "face": "up"}, {"wait": 3}, {"use": "openblocks:imaginary", "on": [1, -1, 1], "face": "up"}, {"wait": 3}, {"ctl": ["inventory"], "expect": "Uses[^a-z]+1\\.0"}, {"use": "openblocks:imaginary", "on": [0, -1, 0], "face": "up"}, {"wait": 3}, {"expect_blocks": [-1, 0, 1, 1, 0, 2, "openblocks:imaginary", "==6"]}, {"expect_blocks": [-2, 0, 0, 3, 0, 0, "openblocks:imaginary", "==0"]}, {"ctl": ["inventory"], "expect": "Uses[^a-z]+1\\.0"}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Steps pasted into imaginary (places used from far to near); passes in im1/im2.
