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

# thaumrust_3: plate hardness and drop when allow_warded_stone is off

BlockWoodenDevice:99-134: off means hardness 2 and it drops itself; on means -1, no drop, and it is restored if removed by anything but a creative player. The block JSON holds only the default -1, and the loot table drops the plate unconditionally, so the glue (thaumcraft-3-arcane-10) must follow the config for both.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be2-owned.
