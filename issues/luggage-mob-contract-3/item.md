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

# luggage_mob contract: add following after a chunk reload

New scenario, not in the contract; expectations are mine. Paste: {"name": "a luggage follows its owner again after its chunk was unloaded", "level": 3, "covers": ["luggage_follow_owner"], "steps": [{"command": "gamemode survival"}, {"hold": "openblocks:luggage"}, {"use_item": true}, {"wait": 5}, {"command": "attribute @e[type=openblocks:luggage_mob,limit=1,sort=nearest] minecraft:movement_speed base set 0"}, {"reload_chunk": true}, {"wait": 20}, {"expect_entity": ["openblocks:luggage_mob", "==1"], "radius": 8}, {"tp": [0, 0, 18]}, {"wait": 5}, {"expect_entity": ["openblocks:luggage_mob", "==0"], "radius": 6}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "Pos"}, {"command": "attribute @e[type=openblocks:luggage_mob,limit=1,sort=nearest] minecraft:movement_speed base set 0.7"}, {"wait": 200}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "Pos"}, {"expect_entity": ["openblocks:luggage_mob", "==1"], "radius": 4}], "area": [8, 24]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

In the contract ("... after its chunk was unloaded"); passed in lu6.
