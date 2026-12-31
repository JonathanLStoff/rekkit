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

# luggage_mob contract: add following after a relog

New scenario, not in the contract; expectations are mine. Paste: {"name": "a luggage follows its owner again after a relog", "level": 3, "covers": ["luggage_follow_owner"], "steps": [{"command": "gamemode survival"}, {"hold": "openblocks:luggage"}, {"use_item": true}, {"wait": 5}, {"relog": true}, {"wait": 40}, {"expect_entity": ["openblocks:luggage_mob", "==1"], "radius": 6}, {"command": "attribute @e[type=openblocks:luggage_mob,limit=1,sort=nearest] minecraft:movement_speed base set 0"}, {"tp": [0, 0, 18]}, {"wait": 5}, {"expect_entity": ["openblocks:luggage_mob", "==0"], "radius": 6}, {"command": "attribute @e[type=openblocks:luggage_mob,limit=1,sort=nearest] minecraft:movement_speed base set 0.7"}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "Pos"}, {"wait": 2}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "Pos"}, {"wait": 2}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "Pos"}, {"wait": 200}, {"expect_entity": ["openblocks:luggage_mob", "==1"], "radius": 4}], "area": [8, 24]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

In the contract ("... after a relog"); passed in lu6.
