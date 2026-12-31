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

# openblocks drawingtable contract: corrected steps for 'the table's slot refuses a stencil: a plain openblocks:stencil (patter'

'insert' of the harness writes into the first free slot and does not ask can_place_item, so it puts in what the slot refuses. A hopper asks. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "the table's slot refuses a stencil: a plain openblocks:stencil (pattern 0) inserted leaves the slot empty", "level": 3, "for": ["drawingtable", "stencil"], "covers": ["one slot accepts an empty slot or an unprepared stencil"], "steps": [{"setblock": [1, 1, 0, "openblocks:drawingtable[facing=north]"]}, {"setblock": [1, 2, 0, "minecraft:hopper[facing=down]"]}, {"insert": [1, 2, 0, "openblocks:stencil", 1]}, {"wait": 30}, {"expect_container": [1, 1, 0, "openblocks:stencil", "==0"]}, {"expect_container": [1, 2, 0, "openblocks:stencil", "==1"]}]}

## Resolution

### 2026-12-30T15:28:11Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
