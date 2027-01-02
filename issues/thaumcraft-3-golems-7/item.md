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

# thaumrust_3: golems flash green on any heal of up to 1 health

EntityGolemBase.java:135-137 sends the flash only with the golem's own aura-paid healing; ours guesses it from the health change (hooks golems/render.rs:230, 274).

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
