---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: prove that a dead player's bricks drop

See LEFT (1). The contract's scenario also expects two item entities, but two bricks lying together merge into one.

## Resolution

### 2026-12-30T07:39:38Z · @conductor

A brick lies behind the player after death (ge4); the contract puts a wall there.
