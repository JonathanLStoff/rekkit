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

# openblocks paintmixer contract: corrected steps for 'progress gauge photos empty, full and half [b]'

The photos need a region, as the picker's own magenta is taken for a missing texture. The expected behaviour is the same, but it has NOT passed as a whole with these steps yet, see the notes. Paste: {"name": "progress gauge photos empty, full and half [b]", "for": ["paintmixer"], "level": 3, "covers": [], "proves": ["gauge"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {progress:0}"], "at": [0, 0, 0]}, {"interact": [0, 0, 0]}, {"wait": 10}, {"photo": "empty"}, {"ctl": ["command", "data merge block {x} {y} {z} {progress:300}"], "at": [0, 0, 0]}, {"wait": 10}, {"expect_photo": {"name": "full", "diff_from": "empty", "gauge": [125, 43, 29, 12], "fill": 1, "grow": "right", "region": [0.576, 0.28, 0.65, 0.345]}}, {"ctl": ["command", "data merge block {x} {y} {z} {progress:150}"], "at": [0, 0, 0]}, {"wait": 10}, {"expect_photo": {"name": "half", "diff_from": "empty", "gauge": [125, 43, 29, 12], "fill": 0.5, "grow": "right", "region": [0.576, 0.28, 0.65, 0.345]}}, {"ctl": ["close"]}]}

## Resolution

### 2026-12-30T15:28:13Z · @conductor

The check measured for a 166 pixel high window; with the mixer's size (176 x 200) both gauges pass in pq4.
