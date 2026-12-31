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

# luggage_mob contract: 'a plain click on the luggage opens its screen...' needs a picture

It reads `screen` but has no expect_photo, so it is played without a window and the game hangs (seen in lug7 for the name tag one). What it expects is unchanged; the copy passed in lug11. Paste: {"name": "a plain click on the luggage opens its screen", "level": 1, "covers": ["opens from the mob's plain click, on the server through the GUI handler case luggage, with the entity id"], "steps": [{"summon": "openblocks:luggage_mob", "at": [0, 1, 0]}, {"wait": 10}, {"ctl": ["screen"], "expect": "\\\"screen\\\"\\W+playing\\b"}, {"photo": "nn_opens_none"}, {"interact_entity": "openblocks:luggage_mob"}, {"wait": 5}, {"ctl": ["screen"], "expect": "\\\"screen\\\"\\W+(container|station|mod|book)\\b"}, {"expect_photo": {"name": "nn_opens", "diff_from": "nn_opens_none", "region": [0.32, 0.2, 0.68, 0.8], "min_changed": 300}}, {"ctl": ["close"]}]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

The scenario has its picture step now; passed in lu5.
