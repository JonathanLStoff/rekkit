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

# autoanvil contract: the 1 020 mB of level 3 are 340 mB of level 1 today

VanillaAnvilLogic line 42 asks max(1, 390/100) = 3 levels; AnvilMenu.createResult of today asks 1 for each material. Decided: rules of today, XP as TileEntityAutoAnvil 132-133. Corrected as "hh fix ..."; the old names still say 1 020 mB and level 3 and should be changed at the merge.

## Resolution

### 2026-12-30T22:46:34Z · @conductor

Renamed and corrected at the merge (4256672f1): 340 mB for one level.
