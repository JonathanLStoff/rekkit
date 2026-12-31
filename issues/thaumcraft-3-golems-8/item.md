---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: golems flash green on any small healing

EntityGolemBase:135-137 sends event 5 only for its own healing from the aura; hooks golems/render.rs:230,274 infers it from any gain of up to 1 health.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
