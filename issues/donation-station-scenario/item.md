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

# donation_station scenario 'station slot takes a porkchop, shows it at slot 300 ...' needs a wait after setblock

A new station has its slot from its first tick; an insert before it answers 'container is full'. Only a wait of 10 is added. Without pictures the run also hung once at `screen` (60 s, run decs2); the same steps with a picture passed. Paste: [{"setblock": [0, 1, 0, "openblocks:donation_station[facing=north]"]}, {"wait": 10}, {"insert": [0, 1, 0, "minecraft:porkchop", 1]}, {"interact": [0, 1, 0]}, {"wait": 10}, {"ctl": ["screen"], "expect": "\"screen\"\\W+(container|station|mod|book)\\b"}, {"expect_slot": [300, "minecraft:porkchop", "==1"]}, {"expect_container": [0, 1, 0, "minecraft:porkchop", "==1"]}, {"expect_data": [0, 1, 0, "Items.*porkchop"]}, {"ctl": ["close"]}, {"reload_chunk": true}, {"wait": 5}, {"expect_container": [0, 1, 0, "minecraft:porkchop", "==1"]}, {"expect_data": [0, 1, 0, "Items.*porkchop"]}]

## Resolution

### 2026-12-30T09:25:26Z · @conductor

Wait added, played in a window; passes (da2).
