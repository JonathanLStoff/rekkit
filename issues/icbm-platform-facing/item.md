---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: platform facing rule when placed without a placer

A platform placed with no player never gets facing, so its build waits forever (build returns false until facing is set). The original defaults a direction; decide the fallback.
