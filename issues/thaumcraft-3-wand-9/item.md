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

# thaumrust_3: the wand must call crystal_core::activate to build the node magnet

Nothing calls glue::blocks::crystal_core::activate yet, so no core can start and nearly every crystal_core and node_magnet scenario fails until it does. The caller (WandManager#createNodeMagnet:103-125: research CRYSTALCORE, fitNodeMagnet, get(..).active false, then 300 vis) belongs to the wand dispatch or multiblock ticket.

## Resolution

### 2026-12-28T06:50:48Z · @conductor

In the text of the ticket that does it.
