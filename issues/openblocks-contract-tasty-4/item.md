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

# openblocks.contract/tasty_clay.json: add 'key B does nothing among serious people'

New, the other half. `for` and `covers` as above. Paste: {"name": "key B does nothing among serious people", "for": ["brick_key"], "level": 3, "covers": ["sends the BOO event only when nasty stuff is allowed (not soSerious; fartTypying or no screen open)"], "steps": [{"settings": {"tomfoolery.weAreSeriousPeople": true}}, {"setblock": [0, 0, -1, "minecraft:stone"]}, {"setblock": [0, 1, -1, "minecraft:stone"]}, {"tp": [0, 0, 1]}, {"look": [0, 0]}, {"command": "gamemode survival"}, {"command": "advancement revoke @s only openblocks:dropped_brick"}, {"command": "scoreboard objectives add obbricks minecraft.custom:openblocks.dropped"}, {"hold": "openblocks:tasty_clay"}, {"use_item": 2}, {"wait": 10}, {"hold": "openblocks:tasty_clay"}, {"use_item": 2}, {"wait": 10}, {"ctl": ["command", "data get entity @s"], "save": {"name": "before", "regex": "Bricks\\W+(\\d+)"}}, {"key": "b"}, {"wait": 5}, {"ctl": ["command", "data get entity @s"], "save": {"name": "after", "regex": "Bricks\\W+(\\d+)"}}, {"expect_value": "$before >= 2"}, {"expect_value": "$after == $before"}, {"ctl": ["close"]}, {"ctl": ["command", "execute unless entity @e[type=item,distance=..8]"], "expect": "passed"}, {"ctl": ["command", "execute if entity @s[advancements={openblocks:dropped_brick=false}]"], "expect": "passed"}, {"ctl": ["command", "execute unless score @s obbricks matches 1.."], "expect": "passed"}, {"command": "scoreboard objectives remove obbricks"}, {"settings": {"tomfoolery.weAreSeriousPeople": true}}]}

## Resolution

### 2026-12-30T09:31:35Z · @conductor

Scenario added to tasty_clay.json; passes in a window (wa2).
