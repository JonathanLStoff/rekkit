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

# contract fan: blade stands still with no power

It allows 5 changed pixels on the whole screen, but the chat lines and the clouds change. Look only at the fan. What is expected stays the same; only how it gets there or is read changes. Corrected steps, played and passed: [{"setblock": [0, 0, 0, "openblocks:fan"]}, {"wait": 5}, {"photo": "zz_c"}, {"wait": 11}, {"expect_photo": {"name": "zz_d", "diff_from": "zz_c", "region": [0.45, 0.856, 0.55, 0.91], "max_changed": 5}}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
