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

# luggage_mob contract: add the creative middle click

New scenario, not in the contract; expectations are mine. Paste: {"name": "a creative middle click gives the luggage and leaves the mob", "level": 3, "covers": ["luggage_mob"], "steps": [{"summon": "openblocks:luggage_mob", "at": [0, 1, 0], "nbt": "{shiny:1b,ItemTag:{Note:7}}"}, {"command": "gamemode creative"}, {"wait": 10}, {"look": [0, 34]}, {"wait": 5}, {"photo": "nn_pick0"}, {"ctl": ["mouse", "middle", "click"]}, {"wait": 10}, {"expect_photo": {"name": "nn_pick", "diff_from": "nn_pick0", "region": [0.31, 0.92, 0.36, 1.0], "min_changed": 100}}, {"expect_entity": ["openblocks:luggage_mob", "==1"], "radius": 8}, {"expect_item": ["openblocks:luggage", "==1"]}, {"ctl": ["command", "data get entity @s SelectedItem"], "expect": "Note[^0-9]+7"}]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

In the contract ("a creative middle click ..."); passed in lu5.
