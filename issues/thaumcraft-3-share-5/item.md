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

# thaumrust_3: share the golems' lid, stands_still, step_aside and walk-to-target helpers

gather.rs, supply.rs, provide.rs, water.rs and essence.rs each keep near-identical private copies (move_lid, stands_still, step_aside, the GoTo goal). A fix in one, for instance to walking, has to be made in all; supply.rs and provide.rs also lack the 'arrived' note that water.rs and essence.rs use to look at once when a walk ends. The files belong to other tickets, so they were not changed here.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
