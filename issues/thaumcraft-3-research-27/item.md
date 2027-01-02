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

# thaumrust_3: research_table.rs must call throw_out and holder of research_table_structure

For thaumcraft-3-research-4. In the block entity's pre_remove_side_effects call research_table_structure::throw_out(level, event): it adds the scribing tools of damage 49 once per research table, from the main half only. Register the seven slots with r.block_container and without block_container_keeps_contents, so that the engine scatters them itself, also when the half turns back into a table; do not push them to event.drops as well. Both halves are the same block, so both get a block entity and a container: use holder(host, level, pos) to open the half with the contents, and keep hoppers out of the state half=other (scenario L6 B). Until then the scenarios on breaking a half cannot pass.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket be2-research-table.
