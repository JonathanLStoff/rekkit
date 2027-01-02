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

# luggage_mob contract: 'the screen stays open 7 blocks from the luggage and closes a...' needs a picture

It reads `screen` but has no expect_photo, so it is played without a window and the game hangs (seen in lug7 for the name tag one). What it expects is unchanged; the copy passed in lug11. Paste: {"name": "the screen stays open 7 blocks from the luggage and closes at 9", "level": 3, "covers": ["valid while the mob is alive and the player is within 8 blocks", "inventory 27 slots normal, 54 special; synced to the client by its size; usable by a player within 8 blocks"], "steps": [{"summon": "openblocks:luggage_mob", "at": [0, 1, 0]}, {"wait": 10}, {"photo": "nn_closes_none"}, {"interact_entity": "openblocks:luggage_mob"}, {"wait": 5}, {"ctl": ["screen"], "expect": "\\\"screen\\\"\\W+(container|station|mod|book)\\b"}, {"expect_photo": {"name": "nn_closes", "diff_from": "nn_closes_none", "region": [0.32, 0.2, 0.68, 0.8], "min_changed": 300}}, {"tp": [0, 0, 7]}, {"wait": 10}, {"ctl": ["screen"], "expect": "\\\"screen\\\"\\W+(container|station|mod|book)\\b"}, {"tp": [0, 0, 9]}, {"wait": 10}, {"ctl": ["screen"], "expect": "\\\"screen\\\"\\W+playing\\b"}], "area": [6, 14]}

## Resolution

### 2026-12-30T19:18:22Z · @conductor

The scenario has its picture step now; passed in lu5.
