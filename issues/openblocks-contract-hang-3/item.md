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

# openblocks contract hang_glider: 'the flight moves a falling player forward' lets the player land first

Same cause. A first correction with a window of 27 ticks failed in gl11 (0.318 measured with a limit of 0.323: position and clock are two reads, up to 2 ticks apart). The steps below run over 100 ticks and check fall and drift within 3 percent; they passed in gl7 under the name 'oo hundred upright', on a build from before the last change of the follow code; flight.rs is older than that build and the flight function was not touched. Paste: {"name": "the flight moves a falling player forward: 20 ticks with the glider drift south more than 1 block", "level": 4, "covers": ["the flight (feature glider_flight) moves the player: vertical and forward numbers on the owner's client and the server copy"], "steps": [{"command": "time set 18000"}, {"hold": "minecraft:stone"}, {"wait": 20}, {"expect_entity": ["openblocks:hang_glider", "==0"], "radius": 3}, {"hold": "openblocks:hangglider"}, {"command": "attribute @s minecraft:gravity base set 0"}, {"tp": [0, 60, -2]}, {"wait": 5}, {"use_item": true}, {"wait": 5}, {"command": "attribute @s minecraft:gravity base set 0.08"}, {"command": "gamemode survival"}, {"wait": 90}, {"state": "ticks", "save": "t0"}, {"state": "position.1", "save": "y0"}, {"state": "position.2", "save": "z0"}, {"wait": 330}, {"state": "ticks", "save": "t1"}, {"state": "position.1", "save": "y1"}, {"state": "position.2", "save": "z1"}, {"expect_value": "$t1 - $t0 > 99"}, {"expect_value": "($y0 - $y1) / ($t1 - $t0) > 0.0504"}, {"expect_value": "($y0 - $y1) / ($t1 - $t0) < 0.0536"}, {"expect_value": "($z1 - $z0) / ($t1 - $t0) > 0.3233"}, {"expect_value": "($z1 - $z0) / ($t1 - $t0) < 0.3433"}, {"command": "gamemode creative"}, {"tp": [0, 0, -2]}]}

## Resolution

### 2026-12-30T17:26:13Z · @conductor

Corrected steps pasted; the same steps passed in gl7.
