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

# thaumrust_3: share the golems' lid, stands_still and step_aside instead of a copy per file

glue/entities/golems/supply.rs repeats move_lid, stands_still and step_aside of gather.rs, where they are private and which this ticket does not own. Make them pub(super), or move them to goals_common.rs, before the stone golems need a third copy.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
