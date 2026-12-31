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

# thaumrust_3: flux goo loses falls and fall relief that belong to another region

mods/thaumrust_3/hooks/src/glue/blocks/flux_goo.rs tick takes all due entries of the dimension; try_to_fall returns when the goo cannot be read, so an entry in another region's chunk is lost. is_over also counts an entity this host cannot find as gone, so a region without the entity removes its fall relief. Leave due entries outside the held chunks queued, remove a relief only where the entity is known to be over (with a time limit for entities that are really gone), and add unit tests.

## Resolution

### 2026-12-28T20:36:41Z · @conductor

Covered by tc3-region-blocks; the mod's files are new and get committed at step 9.
