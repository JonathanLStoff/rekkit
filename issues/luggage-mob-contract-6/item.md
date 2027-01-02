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

# luggage_mob contract: add the way into another dimension

New scenario, not in the contract; expectations are mine. Paste: {"name": "the contents go along into another dimension", "level": 3, "covers": ["luggage_mob"], "steps": [{"summon": "openblocks:luggage_mob", "at": [0, 1, 0]}, {"wait": 10}, {"hold": "minecraft:apple"}, {"interact_entity": "openblocks:luggage_mob"}, {"wait": 5}, {"click_slot": 0, "shift": true}, {"ctl": ["close"]}, {"wait": 5}, {"command": "execute in minecraft:the_nether run forceload add 0 0"}, {"wait": 60}, {"command": "execute as @e[type=openblocks:luggage_mob,limit=1,sort=nearest] in minecraft:the_nether run tp @s 8 200 8"}, {"wait": 5}, {"ctl": ["command", "execute in minecraft:the_nether positioned 8 200 8 run data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "apple"}]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

In the contract, corrected by the lead (selector in the other dimension); the contents came along in lu3 and lu5.
