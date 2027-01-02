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

# openblocks sponge contract: 'an axe mines and drops' depends on who is faster

The item is sometimes picked up before the check. Paste: {"area": [8, 8], "steps": [{"command": "gamemode survival @s"}, {"use": "openblocks:sponge", "on": [0, -1, 0]}, {"wait": 2}, {"expect_block": [0, 0, 0, "openblocks:sponge(?![a-z_])"]}, {"hold": "minecraft:iron_axe"}, {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, {"wait": 15}, {"command": "execute at @s run tp @e[type=item,distance=..12] @s"}, {"wait": 15}, {"expect_item": ["openblocks:sponge", "==1"]}]}

## Resolution

### 2026-12-30T05:19:47Z · @conductor

The dropped item is fetched and counted, whoever is faster; passes (run s3).
