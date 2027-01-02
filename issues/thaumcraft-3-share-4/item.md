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

# thaumrust_3: share the golems' container helpers

move_lid, stands_still, step_aside, the note store and the walk-to-container goal are near copies in golems/gather.rs, supply.rs and provide.rs; they are private there and those files belong to other tickets. Move them to one shared golem file.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
