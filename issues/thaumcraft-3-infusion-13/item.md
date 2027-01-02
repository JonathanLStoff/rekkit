---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: an infusion pays no aspects at all when one of its sources has gone

Severity low. Owner: hook-engineer. Port: mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_sources.rs, take(): if any one source no longer has enough, nothing is taken; infusion_altar.rs taken() then searches once more, and if that fails too it only logs a warning and still gives the result. Java: SlotCraftingInfusionWorkbench#a:34-39 calls takeFromSource on each linked source by itself, so the sources that are still there pay. It shows only when a source is removed or drained within the 20 ticks since the last search and no other holds enough. Fix: when the second search fails too, take the aspects whose source still has enough.

## Resolution

### 2026-12-28T21:38:19Z · @conductor

In tc3-altar-glow / tc3-altar-charge.
