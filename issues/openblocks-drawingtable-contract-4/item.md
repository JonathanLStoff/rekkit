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

# openblocks drawingtable contract: corrected steps for 'the screen opens on right click, and the slot takes an unprepared sten'

click_slot 300 clicks the table's empty slot with nothing on the cursor. Shift-clicking the hotbar slot puts the item in. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "the screen opens on right click, and the slot takes an unprepared stencil from the hand: one is in the slot after the click", "level": 3, "covers": ["one slot accepts an empty slot or an unprepared stencil"], "steps": [{"setblock": [0, 1, 0, "openblocks:drawingtable[facing=north]"]}, {"hold": "openblocks:unprepared_stencil"}, {"interact": [0, 1, 0], "keep": true}, {"wait": 5}, {"ctl": ["screen"], "expect": "\"screen\"\\W+(container|station|mod|book)\\b"}, {"click_slot": 0, "shift": true}, {"ctl": ["close"]}, {"expect_container": [0, 1, 0, "openblocks:unprepared_stencil", "==1"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
