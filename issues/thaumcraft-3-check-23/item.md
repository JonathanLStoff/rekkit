---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check that wands cannot be repaired by combining two

ItemWandBasic sets canRepair = false and isRepairable() = false. Leaving out minecraft:repairable only stops repair with a material; two damaged wands may still combine on an anvil, in a grindstone or in the crafting grid, which data cannot refuse. Not tested in game.

## Resolution

### 2026-12-28T21:15:19Z · @conductor

In ticket tc3-unit-tests.
