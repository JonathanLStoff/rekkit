---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: arrows and other projectiles pass through an entity a mod declares

An arrow summoned right above a cartographer fell through it (runs mapd, mapf, scenario "an arrow at it"). In the original any damage makes it its item (EntityAssistant.func_70097_a lines 80 to 87).
