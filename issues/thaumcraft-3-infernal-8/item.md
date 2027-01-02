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

# thaumrust_3: the infernal furnace must collapse when a part goes

BlockArcaneFurnace#a:116-158 and #restoreBlocks:99-114: the parts turn back into nether brick, obsidian and bars, and a blaze rises. I found no hook for it: under hooks/src/glue only infusion_altar_structure.rs has a neighbor_changed. Until then the 'broken' half of the multiblock check cannot pass. The furnace is placed with CLIENTS only, so such a hook does not fire while it forms. See the open thaumcraft-3-decide-8.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-fixes-a.
