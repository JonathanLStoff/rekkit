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

# contract fan: a survival player 3.5 blocks east is pushed, and its control for a creative player

Same cause as the armour stand: `use` turns the player, so the fan gets angle 0. The creative control passes today only because of that. What is expected stays the same; only how it gets there or is read changes. Corrected steps, played and passed: [{"tp": [0, 0, -2]}, {"state": "position.0", "save": "sx"}, {"tp": [2, 0, 0]}, {"look": [90, 0]}, {"hold": "openblocks:fan"}, {"use": "openblocks:fan", "on": [0, -1, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "angle[^a-z]+(89|90)[^0-9]"]}, {"setblock": [0, 0, 1, "minecraft:redstone_block"]}, {"command": "gamemode survival @s"}, {"tp": [3, 1, 0]}, {"wait": 40}, {"state": "position.0", "save": "x1"}, {"command": "gamemode creative @s"}, {"expect_value": "($x1 - $sx + 0.5) >= 3.6"}] ; creative: [{"tp": [2, 0, 0]}, {"look": [90, 0]}, {"hold": "openblocks:fan"}, {"use": "openblocks:fan", "on": [0, -1, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "angle[^a-z]+(89|90)[^0-9]"]}, {"setblock": [0, 0, 1, "minecraft:redstone_block"]}, {"tp": [3, 1, 0]}, {"wait": 40}, {"ctl": ["command", "data get entity @s Motion"], "expect": "\\[0\\.0d, -?[0-9.]+d, 0\\.0d\\]"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
