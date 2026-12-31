---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# Unit test amber_bearing_stone's fortune formula: uniform 1 to 1 + level

BlockCustomOre:85 gives 1 + nextInt(fortune + 1), uniform. Vanilla's ore_drops bonus gives the same range with more ones, which a live scenario cannot tell apart reliably; check the loot table's function (uniform_bonus_count, bonusMultiplier 1) in a unit test.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
