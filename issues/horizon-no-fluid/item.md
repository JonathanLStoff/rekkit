---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# horizon: no fluid query on ServerHost for a block position

level_fluid_state (levels.rs:928) is not callable from a mod's ServerHost; Cell.fluid is false until it is.
