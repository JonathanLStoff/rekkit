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

# openblocks drawingtable contract: corrected steps for 'the slot refuses a stone held in the hand: the stone stays in the hand'

It passes as written, but proves nothing: click_slot 300 clicks an empty slot with nothing on the cursor. Shift-clicking the stone tries to put it in. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "the slot refuses a stone held in the hand: the stone stays in the hand and the slot stays empty [b]", "level": 3, "covers": ["one slot accepts an empty slot or an unprepared stencil"], "steps": [{"setblock": [0, 1, 0, "openblocks:drawingtable[facing=north]"]}, {"hold": "minecraft:stone"}, {"interact": [0, 1, 0], "keep": true}, {"wait": 5}, {"click_slot": 0, "shift": true}, {"ctl": ["close"]}, {"expect_container": [0, 1, 0, "minecraft:stone", "==0"]}, {"expect_item": ["minecraft:stone", "==1"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
