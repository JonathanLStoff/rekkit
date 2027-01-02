---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a mod's goals are lost on a mob built on a worker thread

Read in horizon-mod-vocab/src/parts/entities.rs (entity_parts) and its warning seen in lug2, lug3, lug9, lug10. The luggage avoids it; a mob with register_goals would stand still after a load.
