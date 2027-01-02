---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: key_mapping_pre is not told of horizon-ctl's mouse clicks, though its doc says agent control's are included

Seen in the first live run: a press made with horizon-ctl `mouse` never reaches the hook, so a mod that listens there cannot be tested by scenarios. The gun now uses client_click_input.
