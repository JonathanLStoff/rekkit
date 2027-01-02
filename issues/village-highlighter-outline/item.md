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

# village_highlighter outline: redstone 15 needs villagers below 35% of doors, not just a village

Java TileEntityVillageHighlighter.getSignalStrength (lines 93-95) returns 15 only when canVillagersBreed() is true, and canVillagersBreed (lines 80-91) requires a village containing the block with getNumVillagers() < (int)(getNumVillageDoors() * 0.35). The outline and spec say '15 while the block stands in a village'. The port has no village records (the one difference), so it must either read the population from the village-marking step or the outline must say the port's rule. Decide which, and write the attribute text to match.

## Resolution

### 2026-12-30T00:47:18Z · @conductor

Same finding as openblocks-outline-village: decision 17.
