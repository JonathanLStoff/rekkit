---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks spongeonastick contract: a scenario for creative

Played and passed. Paste: {"area": [8, 8], "steps": [{"command": "gamemode creative @s"}, {"command": "tick freeze"}, {"setblock": [1, 0, -1, "minecraft:water"]}, {"hold": "openblocks:spongeonastick"}, {"use_item": true}, {"wait": 2}, {"expect_block": [1, 0, -1, "air(?![a-z_])"]}, {"ctl": ["inventory"], "expect": "durability_left[^0-9]+256(?![0-9])"}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T05:19:47Z · @conductor

Scenario added; passes in the game (run s4).
