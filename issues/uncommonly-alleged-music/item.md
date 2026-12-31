---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract: 'thirty rolls: 4 to 8 stacks' uses {x} {y} {z} that are never filled in

The harness sends `loot replace block {x} {y} {z} container.0 27 loot thaumrust_3:chests/wizard_tower` as written and the game answers 'Expected integer', so the scenario proves nothing about the chest. It needs a step that sets the place, or fixed coordinates. The table itself is now uniform 4 to 8 (unit test).

## Resolution

### 2026-12-28T22:36:07Z · @conductor

Taken into the contract and the spec.
