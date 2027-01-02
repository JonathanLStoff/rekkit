---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: level_roll_loot takes no seed

A chest saved with LootTable and LootTableSeed that comes down where it cannot be placed is rolled with level_roll_loot, which draws from the table's or level's random: its loot is not what the seed would have given had the chest been opened. Unseeded chests are not affected.
