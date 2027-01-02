---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# spec: the world bottom is y 0 in the original (afterBlockPlaced: y <= 0 returns); the port's world bottom differs

the column stops at y 0 in the original; the port must stop above its own bottom in the same way, and this is not in the contract yet

## Resolution

### 2026-12-30T00:42:38Z · @conductor

Decided: one cell above the world's lowest cell. Decision 9 in groups.md.
