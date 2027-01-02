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

# luggage contract: add that placing and picking up never doubles

New scenario, not in the contract; expectations are mine. Paste: {"name": "a luggage given, placed, picked up and placed again never doubles", "level": 3, "covers": ["luggage", "luggage_item_form"], "steps": [{"command": "gamemode survival"}, {"command": "give @s openblocks:luggage[custom_data={size:54,Note:7}]"}, {"wait": 20}, {"expect_entity": ["minecraft:item", "==0"], "radius": 10}, {"use_item": true}, {"wait": 40}, {"ctl": ["command", "execute if entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest,nbt={\"horizon:attachments\":{openblocks:{luggage:{value:{Items:[{id:\"openblocks:luggage\"}]}}}}}]"], "expect": "Test failed"}, {"expect_item": ["openblocks:luggage", "==0"]}, {"key": "shift", "action": "down"}, {"wait": 5}, {"interact_entity": "openblocks:luggage_mob"}, {"wait": 5}, {"key": "shift", "action": "up"}, {"wait": 20}, {"expect_entity": ["openblocks:luggage_mob", "==0"], "radius": 10}, {"expect_entity": ["minecraft:item", "==0"], "radius": 10}, {"expect_item": ["openblocks:luggage", "==1"]}, {"use_item": true}, {"wait": 40}, {"expect_entity": ["openblocks:luggage_mob", "==1"], "radius": 10}, {"ctl": ["command", "execute if entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest,nbt={\"horizon:attachments\":{openblocks:{luggage:{value:{Items:[{id:\"openblocks:luggage\"}]}}}}}]"], "expect": "Test failed"}, {"expect_item": ["openblocks:luggage", "==0"]}]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

In the contract ("... never doubles"); passed in lu5 and lgB.
