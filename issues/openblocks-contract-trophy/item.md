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

# openblocks contract trophy.json: correct the steps of 'a chicken trophy is drawn over its block as a mob'

The camera looks level, so the block is at the bottom edge outside the compared region; the region has 0 changed pixels although the chicken is drawn. Proved in run trophy-fix2 (drawn). Paste: {"name": "a chicken trophy is drawn over its block as a mob", "steps": [{"look": [0, 30]}, {"wait": 5}, {"photo": "empty"}, {"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:1}"], "at": [0, 0, 0]}, {"wait": 3}, {"wait": 5}, {"expect_photo": {"name": "chicken", "diff_from": "empty", "min_changed": 300, "region": [0.25, 0.2, 0.68, 0.88]}}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Steps pasted; passes drawn (ta2), picture looked at.
