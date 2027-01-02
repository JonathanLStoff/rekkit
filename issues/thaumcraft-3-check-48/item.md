---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: check whether an anvil joins two damaged wands

Horizon's doc of is_combine_repairable says the anvil keeps vanilla's test and does not ask. Not tried, and the 1.4.7 anvil's rule for canRepair = false items was not looked up, so it is open whether this is a difference and whether another anvil hook can forbid it.

## Resolution

### 2026-12-29T05:26:05Z · @conductor

Tried: the anvil joins two worn wands. Kept: vanilla 1.4.7's anvil, as far as known, never asked whether an item may be repaired; only the crafting grid did, and there two worn wands give nothing. Scenario added.
