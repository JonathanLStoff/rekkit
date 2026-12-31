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

# luggage_mob contract: add /kill and void damage

New scenario, not in the contract; expectations are mine. Paste: {"name": "kill removes a luggage and nothing else hurts it", "level": 3, "covers": ["luggage_mob"], "steps": [{"summon": "openblocks:luggage_mob", "at": [0, 1, 0]}, {"wait": 10}, {"command": "damage @e[type=openblocks:luggage_mob,limit=1,sort=nearest] 100 minecraft:out_of_world"}, {"wait": 30}, {"expect_entity": ["openblocks:luggage_mob", "==1"], "radius": 8}, {"command": "kill @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"}, {"wait": 40}, {"expect_entity": ["openblocks:luggage_mob", "==0"], "radius": 8}, {"expect_entity": ["minecraft:item", "==0"], "radius": 8}]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

In the contract ("kill removes a luggage and nothing else hurts it"); passed in lu6.
