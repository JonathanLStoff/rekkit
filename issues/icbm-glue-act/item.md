---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm glue: Act::Push must set the velocity-changed flag on the entity

pushEntities sets isAirBorne = true so clients get the motion; the blast only emits Act::Push.
