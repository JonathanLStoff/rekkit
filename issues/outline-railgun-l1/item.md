---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# Outline: railgun L1 says needs air above, spec says no check

planning/mods/icbm.parts/sentry_turrets.md lines 263-265 and 304: canPlaceBlockAt checks only the platform below; onCreate overwrites the block above
