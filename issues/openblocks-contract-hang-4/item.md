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

# openblocks contract hang_glider: the two sneaking scenarios need a correction that still has to be played to the end

Same cause as the others. Every check of the steps below held in gl10, but that run was cut off, so it is no pass: play them again before they go into the contract. FALL: {"name": "sneaking in the glider falls about 0.176 a tick: 20 ticks lose 2.8 to 4 blocks", "level": 4, "covers": ["the flight (feature glider_flight) moves the player: vertical and forward numbers on the owner's client and the server copy"], "steps": [{"command": "time set 18000"}, {"hold": "openblocks:hangglider"}, {"command": "attribute @s minecraft:gravity base set 0"}, {"tp": [0, 60, -2]}, {"wait": 3}, {"use_item": true}, {"wait": 3}, {"key": "shift", "action": "down"}, {"command": "attribute @s minecraft:gravity base set 0.08"}, {"wait": 10}, {"wait": 90}, {"state": "position.1", "save": "s0"}, {"state": "ticks", "save": "t0"}, {"wait": 330}, {"state": "position.1", "save": "s1"}, {"state": "ticks", "save": "t1"}, {"key": "shift", "action": "up"}, {"expect_value": "$t1 - $t0 > 99"}, {"expect_value": "($s0 - $s1) / ($t1 - $t0) > 0.1707"}, {"expect_value": "($s0 - $s1) / ($t1 - $t0) < 0.1813"}, {"command": "gamemode creative"}, {"tp": [0, 0, -2]}]} DIVE: {"name": "sneaking in the glider dives with the sneak numbers: 20 ticks move the player more than 6 blocks forward [b]", "level": 4, "covers": ["the flight (feature glider_flight) moves the player: vertical and forward numbers on the owner's client and the server copy"], "steps": [{"command": "time set 18000"}, {"hold": "openblocks:hangglider"}, {"command": "attribute @s minecraft:gravity base set 0"}, {"tp": [0, 60, -2]}, {"wait": 3}, {"use_item": true}, {"wait": 3}, {"key": "shift", "action": "down"}, {"command": "attribute @s minecraft:gravity base set 0.08"}, {"wait": 10}, {"wait": 90}, {"state": "position.2", "save": "sz0"}, {"state": "ticks", "save": "t0"}, {"wait": 330}, {"state": "position.2", "save": "sz1"}, {"state": "ticks", "save": "t1"}, {"key": "shift", "action": "up"}, {"expect_value": "$t1 - $t0 > 99"}, {"expect_value": "($sz1 - $sz0) / ($t1 - $t0) > 1.0778"}, {"expect_value": "($sz1 - $sz0) / ($t1 - $t0) < 1.1444"}, {"command": "gamemode creative"}, {"tp": [0, 0, -2]}], "for": ["hangglider", "hang_glider"]}

## Resolution

### 2026-12-30T17:26:13Z · @conductor

Corrected steps pasted; both pass in gl12, which ended by itself.
