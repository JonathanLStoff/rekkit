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

# luggage_mob contract: 'a name tag in hand names the luggage and opens no screen; th...' needs a picture

It reads `screen` but has no expect_photo, so it is played without a window and the game hangs (seen in lug7 for the name tag one). What it expects is unchanged; the copy passed in lug11. Paste: {"name": "a name tag in hand names the luggage and opens no screen; then a click opens the screen under that name", "level": 3, "covers": ["plain click opens its screen (sound random.chestopen); a name tag in hand passes through to naming", "title is the custom name, else the lang key openblocks.gui.luggage"], "steps": [{"summon": "openblocks:luggage_mob", "at": [0, 1, 0]}, {"wait": 10}, {"hold": "minecraft:name_tag[custom_name=\"Bob\"]"}, {"interact_entity": "openblocks:luggage_mob"}, {"wait": 5}, {"ctl": ["screen"], "expect": "\\\"screen\\\"\\W+playing\\b"}, {"ctl": ["command", "data get entity @e[type=openblocks:luggage_mob,limit=1,sort=nearest]"], "expect": "CustomName[^A-Za-z]+Bob"}, {"command": "clear @s"}, {"photo": "nn_named_none"}, {"interact_entity": "openblocks:luggage_mob"}, {"wait": 5}, {"ctl": ["screen"], "expect": "\\\"screen\\\"\\W+(container|station|mod|book)\\b"}, {"expect_photo": {"name": "nn_named", "diff_from": "nn_named_none", "region": [0.32, 0.2, 0.68, 0.8], "min_changed": 300}}, {"ctl": ["screen"], "expect": "Bob"}, {"ctl": ["close"]}]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

The scenario has its picture step now; passed in lu5.
