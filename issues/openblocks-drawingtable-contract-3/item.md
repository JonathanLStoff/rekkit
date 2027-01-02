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

# openblocks drawingtable contract: corrected steps for 'the stencil the table made (BORDER) is the item a canvas drops: a use '

The harness player is creative after its setup, so nothing is used up: it needs 'gamemode survival @s'. The dropped item falls at the player's feet and is picked up, so the steps read it in the inventory. 'use' with components also gives one more stencil. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "the stencil the table made (BORDER) is the item a canvas drops: a use puts it on the north side, and a squeegee takes it off as openblocks:stencil with damage 1 [b]", "level": 4, "covers": ["the stencil made here is the same item a canvas drops and a stencil use places"], "steps": [{"command": "gamemode survival @s"}, {"setblock": [0, 1, 0, "openblocks:drawingtable[facing=north]"]}, {"setblock": [1, 1, 0, "openblocks:canvas"]}, {"insert": [0, 1, 0, "openblocks:unprepared_stencil", 1]}, {"interact": [0, 1, 0]}, {"click_at": [116, 40], "size": [176, 172]}, {"wait": 2}, {"click_at": [88, 63], "size": [176, 172]}, {"wait": 5}, {"click_slot": 300, "shift": true}, {"ctl": ["close"]}, {"ctl": ["select", "openblocks:stencil"]}, {"wait": 3}, {"interact": [1, 1, 0], "keep": true}, {"wait": 5}, {"expect_item": ["openblocks:stencil", "==0"]}, {"hold": "openblocks:squeegee"}, {"use": "openblocks:squeegee", "on": [1, 1, 0], "keep": true}, {"wait": 5}, {"tp": [1, 0, -1]}, {"wait": 30}, {"expect_item": ["openblocks:stencil", "==1"]}, {"ctl": ["inventory"], "expect": "floats[^0-9]+1(?![0-9])"}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
