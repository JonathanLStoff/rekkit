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

# openblocks contract hang_glider: 'deployed in the air' counts server ticks and lets the player land first

The server runs at 60 ticks a second in the harness, the flight at the client's 20; 'wait' counts the server's. The scenario now measures by the client's clock. Passed in gl11. Paste: {"name": "deployed in the air: the fall with a glider is about 0.052 a tick, where a bare fall of 20 ticks loses over 8 blocks", "level": 3, "covers": ["deployed (flying) when the player is off the ground, not in water and not sleeping; the deployed flag reaches every client (synced flag, default 1 before the first tick)"], "steps": [{"command": "time set 18000"}, {"hold": "minecraft:stone"}, {"command": "attribute @s minecraft:gravity base set 0"}, {"tp": [0, 20, -2]}, {"wait": 3}, {"state": "position.1", "save": "b0"}, {"command": "attribute @s minecraft:gravity base set 0.08"}, {"wait": 60}, {"state": "position.1", "save": "b1"}, {"expect_value": "($b0 - $b1) > 8"}, {"command": "time set 18000"}, {"hold": "openblocks:hangglider"}, {"command": "attribute @s minecraft:gravity base set 0"}, {"tp": [0, 20, -2]}, {"wait": 3}, {"use_item": true}, {"wait": 3}, {"command": "attribute @s minecraft:gravity base set 0.08"}, {"wait": 10}, {"state": "position.1", "save": "g0"}, {"state": "ticks", "save": "t0"}, {"wait": 60}, {"state": "position.1", "save": "g1"}, {"state": "ticks", "save": "t1"}, {"expect_value": "($g0 - $g1) / ($t1 - $t0) > 0.045"}, {"expect_value": "($g0 - $g1) / ($t1 - $t0) < 0.06"}, {"command": "gamemode creative"}, {"tp": [0, 0, -2]}]}

## Resolution

### 2026-12-30T17:26:13Z · @conductor

Corrected steps pasted; passes in gl11.
