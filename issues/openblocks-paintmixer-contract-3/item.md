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

# openblocks paintmixer contract: corrected steps for 'reserved slot takes nothing [b]'

'item replace' puts anything into any slot. A hopper asks the slots. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "reserved slot takes nothing [b]", "for": ["paintmixer"], "level": 3, "covers": ["six inventory slots: paint (a paint can with damage 0 or a milk bucket), reserved (nothing), and cyan, magenta, yellow, black dye slots"], "steps": [{"setblock": [0, 0, 0, "openblocks:paintmixer[facing=north]"]}, {"setblock": [0, 1, 0, "minecraft:hopper[facing=down]"]}, {"insert": [0, 1, 0, "minecraft:paper", 1]}, {"wait": 30}, {"expect_container": [0, 0, 0, "minecraft:paper", "==0"]}, {"expect_container": [0, 1, 0, "minecraft:paper", "==1"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
