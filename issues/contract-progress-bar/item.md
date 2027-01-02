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

# contract: 'progress bar at half ...' measures a moving bar

The bar runs on until the picture is taken (20 of 29 px in jjd2). After the photo progress_empty: {"ctl": ["command", "tick freeze"]}, {"ctl": ["command", "data merge block {x} {y} {z} {progress:20,tank:{FluidName:\"xpjuice\",Amount:160}}"], "at": [0, 0, 0]}, the expect_photo unchanged, {"ctl": ["command", "tick unfreeze"]}, {"ctl": ["close"]}. Passed so in jjd3. It shows the drawing only; that the work moves the bar is seen in jjd2's picture.

## Resolution

### 2026-12-31T14:25:25Z · @conductor

Read in the contract as it stands today by the lead: the clock is frozen and progress set to 20. Passed so in jjd3.
