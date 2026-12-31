---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# contract: the bottler's gauge is the fluid's inside, not its frame

GuiComponentTankLevel draws the fluid 3 px inside the 17 x 37 frame. In 'tank fills from the tank on its XP side ...' use "gauge": [143, 21, 11, 31], "size": [176, 151] and "fill": 0.45 at half (17 - 3 of 31), 1 at full. Failed as written in jjd2, passed so in jjd3.

## Resolution

### 2026-12-31T14:25:25Z · @conductor

Read in the contract as it stands today by the lead: gauge [143, 21, 11, 31] and 0.45 are in. Passed so in jjd3.
