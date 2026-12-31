---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the infernal furnace must call glue::smelting_bonus::roll

glue/blocks/infernal_furnace.rs is still empty, so the L1 smelting_bonus scenarios cannot pass yet. Call roll once for each result item thrown out, with the input stack and the number of bellows (TileArcaneFurnace#ejectItem:227-251).

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
