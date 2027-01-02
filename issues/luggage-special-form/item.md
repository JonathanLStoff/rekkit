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

# luggage_special_form contract: add lightning with the screen open

New scenario, not in the contract; expectations are mine. Paste: {"name": "lightning while its screen is open loses nothing", "level": 3, "covers": ["luggage_special_form"], "steps": [{"summon": "openblocks:luggage_mob", "at": [0, 1, 0]}, {"wait": 10}, {"hold": "minecraft:apple"}, {"interact_entity": "openblocks:luggage_mob"}, {"wait": 5}, {"ctl": ["command", "summon minecraft:lightning_bolt {x} {y} {z}"], "at": [0, 0, 0]}, {"wait": 10}, {"click_slot": 0}, {"click_slot": 326}, {"ctl": ["close"]}, {"wait": 5}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "shiny[^a-z0-9]+1b"}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "apple"}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "Slot[^0-9]+26b"}, {"expect_item": ["minecraft:apple", "==0"]}]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

In the contract ("lightning while its screen is open loses nothing"); passed in lu5 or lu6 and lgA.
