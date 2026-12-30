---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: achingly-humdrum-wall
---

# rustbm: LookHelper.getAngleDif kept quirk (no absolute value)

Yaw or pitch differences above 180 degrees wrap negative and pass the 10-degree aim test, so turrets fire at targets they are not aimed at. Kept as the original behaviour; flagged for a later decision.
