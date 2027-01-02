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

# contract fan: fan breaks and drops itself as its default item

The player mines in creative, which drops nothing, and the check comes before the item is picked up. What is expected stays the same; only how it gets there or is read changes. Corrected steps, played and passed: [{"setblock": [0, 0, 0, "openblocks:fan"]}, {"command": "gamemode survival @s"}, {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, {"wait": 30}, {"expect_block": [0, 0, 0, "minecraft:air"]}, {"expect_item": ["openblocks:fan", ">=1"]}, {"command": "gamemode creative @s"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
