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

# openblocks contract tasty_clay: the brick count is absent until the first brick

The port writes Bricks only once there is one, so $bricks_before has no number to read. What is expected stays the same. Passed, Paste: [{"command": "gamemode survival"}, {"hold": "openblocks:tasty_clay"}, {"use_item": 2}, {"wait": 10}, {"ctl": ["command", "data get entity @s"], "save": {"name": "bricks_before", "regex": "Bricks\\W+(\\d+)"}}, {"hold": "openblocks:tasty_clay"}, {"use_item": 2}, {"wait": 10}, {"ctl": ["command", "data get entity @s"], "save": {"name": "bricks_after", "regex": "Bricks\\W+(\\d+)"}}, {"expect_value": "$bricks_after == $bricks_before + 1"}]

## Resolution

### 2026-12-30T07:39:38Z · @conductor

Steps count from the first brick on; passes (ge1).
