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

# thaumrust_3: crucible must implement AspectHolder for `aspect get|set`

glue/blocks/crucible.rs is still an empty register, so the command answers '<block> holds no aspects' there. Its ticket implements the trait AspectHolder (in glue/commands.rs) and adds a line to HOLDERS. The air_shard scenarios read a crucible with aspect get.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-crucible-melt.
