---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane_bore native code must set the wand and hung block states

Glue arcane_bore.rs: set wand=true while slot 0 holds a wand of excavation, or the scenario 'a wand in the slot lengthens the bore's box by one block' fails; set hung=true when the base is above, or a hung bore draws its plate at the bottom. Keep both when a casting wand changes facing.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket be1-bore-state (its text names this issue).
