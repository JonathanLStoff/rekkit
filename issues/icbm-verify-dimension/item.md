---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: verify the dimension key matches between block_signal and tick

block_signal keys the kept mask by event.dimension.key().id(), tick by LevelRef::dimension_id(). If the two strings differ, redstone never reaches neighbours. Check on the first live run (contract L6 scenario).
