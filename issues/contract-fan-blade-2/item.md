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

# contract fan: 'blade turns while powered' passes with a still blade

Its 20 changed pixels can come from the chat or the clouds. Give its last check "region": [0.45, 0.856, 0.55, 0.91], and avoid a wait near 11 ticks: the blade turns 1 radian a tick and looks the same again after 11. Not played in that form; the behaviour was shown by the pictures named in the notes.

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The check now looks only at the blade, 4 ticks apart; passes (trans11), and the still blade's check allows 5 pixels there.
