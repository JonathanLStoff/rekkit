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

# openblocks outline: village_highlighter signal is 'breedable village', not 'in a village'

The outline says redstone 15 'while the block stands in a village'. The Java (TileEntityVillageHighlighter.java:93-95 getSignalStrength -> canVillagersBreed at lines 80-91) gives 15 only when a village containing the block has fewer villagers than (int)(doors * 0.35). The port has no village records, so the outline should say which rule the port uses (level_is_village as a stand-in, with a note), and the breeding threshold should be a stated difference.

## Resolution

### 2026-12-30T00:47:18Z · @conductor

The port's one stated difference: the game no longer counts a village's doors with its villagers. Decision 17 in groups.md.
