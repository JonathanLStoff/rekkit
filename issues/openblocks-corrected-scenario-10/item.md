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

# openblocks: corrected scenario: the round of eight modes

The same use_item fault, and the inventory step prints no tooltip: the chat line and Mode 0b are read. Passed in img20. Paste: {"name": "eight sneak clicks wrap the mode back to block (the tooltip says Placement mode: Block) [b]", "level": 3, "covers": ["eight modes with cost (block 1.0, panel 0.5, half 0.5, stairs 0.75; inverted 1.5, 1.0, 1.0, 1.25); sneak right click in the air cycles the mode"], "steps": [{"hold": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:0b}]"}, {"look": [0, -60]}, {"key": "shift", "action": "down"}, {"wait": 5}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"key": "shift", "action": "up"}, {"wait": 5}, {"expect_message": "Placement mode: Block"}, {"ctl": ["inventory"], "expect": "Mode[^a-z]+0b"}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Mouse clicks and the chat line for the eight modes; passes in im5.
