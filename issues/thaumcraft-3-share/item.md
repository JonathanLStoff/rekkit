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

# thaumrust_3: share the slot code of arcane_worktable.rs and infusion_altar.rs

put, shift_click, consume, charge_wand, set_vis, the viewers' bookkeeping and the pickup check are private in glue/blocks/arcane_worktable.rs, which I do not own, so infusion_altar.rs has its own copies. A fix in one must now be made in both; one shared glue module would end that.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
