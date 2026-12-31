---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# openblocks paint: ItemStencil icon index out of range

Stencil.values()[dmg] has no bounds check

## Resolution

### 2026-12-30T15:28:13Z · @conductor

Damage 15 and above is refused (unit test, and a scenario that passes).
