---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# horizon-or-rustbm: anti-gravitational floating blocks must land when the 2401 ticks end

No end-of-blast act in mods/icbm/src/blasts/anti_gravitational.rs (after LAST_CALL 2400) and no flying-block lifetime; movers.rs settle (line 433) has no gravity-0 filter, so a filtered settle is needed in movers.rs (not owned by this ticket).
