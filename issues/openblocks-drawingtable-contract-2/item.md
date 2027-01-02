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

# openblocks drawingtable contract: corrected steps for 'Draw with three unprepared stencils and the right button once (pattern'

The harness player is creative after its setup, so nothing is used up: it needs 'gamemode survival @s'. 'use' with components also gives one more stencil, so the drawn one is selected and clicked with. The expected behaviour is the same; it passed in the game with these steps. Paste: {"name": "Draw with three unprepared stencils and the right button once (pattern 1, BORDER): three stencils come out, and a use puts BORDER on the canvas's north side; the stack loses one [b]", "level": 3, "covers": ["the Draw button turns the slot's unprepared stencil into a stencil of the chosen pattern, same count, pattern as damage"], "steps": [{"command": "gamemode survival @s"}, {"setblock": [0, 1, 0, "openblocks:drawingtable[facing=north]"]}, {"setblock": [1, 1, 0, "openblocks:canvas"]}, {"insert": [0, 1, 0, "openblocks:unprepared_stencil", 3]}, {"interact": [0, 1, 0]}, {"click_at": [116, 40], "size": [176, 172]}, {"wait": 2}, {"click_at": [88, 63], "size": [176, 172]}, {"wait": 5}, {"expect_container": [0, 1, 0, "openblocks:stencil", "==3"]}, {"click_slot": 300, "shift": true}, {"ctl": ["close"]}, {"expect_item": ["openblocks:stencil", "==3"]}, {"ctl": ["select", "openblocks:stencil"]}, {"wait": 3}, {"interact": [1, 1, 0], "keep": true}, {"wait": 5}, {"expect_data": [1, 1, 0, "stencilsNorth[\\s\\S]*stencil[^A-Za-z]+BORDER"]}, {"expect_item": ["openblocks:stencil", "==2"]}]}

## Resolution

### 2026-12-30T15:28:12Z · @conductor

Steps pasted, what it expects is unchanged; passed in pq1 to pq4 on 2026-12-30.
