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

# openblocks: empty paint can scenario hangs without a window

`screen` without an expect_photo is played without a window and ends the run (tt8: 3 of 11 played); the bucket is picked up, so it is counted in the inventory. Played, passes. Paste: {"name": "empty paint can goes at the next right click, with no screen", "for": ["paintcan"], "level": 3, "covers": ["right click with an empty can (amount 0) removes it at the next click, no GUI"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintcan[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {color:255,amount:0}"], "at": [0, 0, 0]}, {"photo": "can"}, {"interact": [0, 0, 0]}, {"wait": 3}, {"expect_block": [0, 0, 0, "air"]}, {"expect_photo": {"name": "gone", "diff_from": "can", "region": [0.25, 0.2, 0.68, 0.88], "min_changed": 300}}, {"ctl": ["screen"], "expect": "\"screen\"\\W+playing\\b"}, {"tp": [0, 0, -1]}, {"wait": 15}, {"expect_item": ["minecraft:bucket", "==1"]}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Bucket counted in the inventory, no screen step; passes in pa1/pa2.
