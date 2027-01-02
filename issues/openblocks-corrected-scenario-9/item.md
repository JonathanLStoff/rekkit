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

# openblocks: corrected scenario: the half panel mode

The harness step use_item lets go of shift, so its second click is no sneak click (state said sneaking false); mouse clicks keep it. Passed in img20. Paste: {"name": "a half-height panel placed in the half mode has height 0.5", "level": 1, "covers": ["block state shape (block, panel, half_panel, stairs), facing (stairs), view (normal, solid_only, ghost): 21 states"], "steps": [{"hold": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:0b}]"}, {"look": [0, -60]}, {"key": "shift", "action": "down"}, {"wait": 5}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"ctl": ["mouse", "right", "click"]}, {"wait": 6}, {"key": "shift", "action": "up"}, {"wait": 5}, {"expect_message": "Half-height panel"}, {"use": "openblocks:imaginary", "on": [2, -1, 2]}, {"wait": 3}, {"expect_data": [2, 0, 2, "PanelHeight[^a-z]+0\\.5"]}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Mouse clicks instead of use_item for the half panel; passes in im5.
