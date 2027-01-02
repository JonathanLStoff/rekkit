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

# openblocks.contract/blockbreaker.json: replace 'right-click opens no screen'

Only the way there: without an expect_photo the run has no window and `screen` hangs for 60 s. Paste: {"name": "right-click opens no screen", "level": 3, "covers": ["no energy, no fluid, no GUI, no sound of its own beyond the piston sound on each break (tile.piston.in, 0.5 volume, pitch 0.6 to 0.75)"], "steps": [{"setblock": [0, 1, 0, "openblocks:blockbreaker[facing=down]"]}, {"wait": 2}, {"interact": [0, 1, 0]}, {"wait": 5}, {"ctl": ["screen"], "expect": "\"screen\"\\W+playing\\b"}, {"expect_photo": {"name": "none", "min_colors": 8}}]}

## Resolution

### 2026-12-30T09:31:35Z · @conductor

Played in a window; passes (wa2).
