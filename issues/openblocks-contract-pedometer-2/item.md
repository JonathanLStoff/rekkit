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

# openblocks contract pedometer: the moving-icon scenario looks at the hotbar and passes from the background

Only the item in the hand has the moving picture; the region [0.35, 0.9, 0.65, 1.0] is the hotbar, whose picture never changes, and the world moving behind it passes the check. Steps that passed and were looked at, Paste: [{"hold": "openblocks:pedometer"}, {"command": "attribute @s minecraft:gravity base set 0"}, {"tp": [0, 60, 0]}, {"look": [0, -90]}, {"wait": 20}, {"command": "tick freeze"}, {"photo": "still"}, {"command": "tick step 3"}, {"wait": 5}, {"expect_photo": {"name": "still_later", "diff_from": "still", "region": [0.7, 0.5, 1.0, 1.0], "min_changed": 0, "max_changed": 1000}}, {"command": "attribute @s minecraft:gravity base set 0.02"}, {"wait": 10}, {"photo": "moving"}, {"command": "tick step 3"}, {"wait": 5}, {"expect_photo": {"name": "moving_later", "diff_from": "moving", "region": [0.7, 0.5, 1.0, 1.0], "min_changed": 3000}}, {"command": "tick unfreeze"}, {"command": "attribute @s minecraft:gravity base set 0.08"}]

## Resolution

### 2026-12-30T07:39:21Z · @conductor

The check looks at the item in the hand with the game frozen; passes (gd2).
