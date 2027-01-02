---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 outline and spec: breaking the infernal furnace releases a Blaze and restores its blocks

BlockArcaneFurnace:99-158: when a checked cell is gone every cell turns back to nether brick, obsidian or bars, the lava vanishes, one Blaze spawns above it and the stored items are lost. Neither the outline's attributes nor the spec's Infernal Furnace section says so; contract B tests it in its multiblock and in the scenario 'broken, what it held is lost'.
