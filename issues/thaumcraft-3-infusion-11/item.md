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

# thaumrust_3: infusion_altar.rs must call infusion_altar_structure::first and throw_out

For thaumcraft-3-infusion-7, which owns the block entity. Its container needs r.block_container_keeps_contents, and its pre_remove_side_effects must call throw_out(event), else the grid and wand are lost or the uncrafted result drops too. A right click on any part must open the menu at first(host, level, pos). Slots must be grid 0-8, output 9, wand 10. All four parts are one block id, so the block entity of parts 2-4 must stay empty and not tick.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket be2-altar-craft.
